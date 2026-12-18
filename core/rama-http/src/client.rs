//! Klien HTTP sopan untuk inti aplikasi (aturan jaringan docs/ARCHITECTURE.md):
//!
//! - User-Agent khusus aplikasi (disingkan oleh pemanggil lewat [`ClientConfig`]).
//! - Maksimum [`ClientConfig::max_concurrent`] permintaan bersamaan (default 2).
//! - Jarak minimum antar permintaan ([`ClientConfig::min_interval`], default
//!   1.1 detik — berlaku untuk aplikasi maupun CI).
//! - Backoff eksponensial + jitter pada 429/503, menghormati `Retry-After`.
//! - Cache bersyarat ETag/Last-Modified.
//! - Anggaran permintaan sebagai jaring pengaman anti-crawling.
//! - Allowlist metode: GET/HEAD; POST hanya ke path login (kebijakan).
//!
//! Kredensial HTTP Basic (bila dipasang) hanya hidup sebagai header permintaan;
//! tidak pernah dicetak, dicatat, atau disimpan di mana pun.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use reqwest::header::{
    CONTENT_RANGE, CONTENT_TYPE, ETAG, IF_MODIFIED_SINCE, IF_NONE_MATCH, LAST_MODIFIED, LOCATION,
    RANGE, RETRY_AFTER, WWW_AUTHENTICATE,
};
use reqwest::redirect::Policy;
use reqwest::{Client, Method};
use tokio::sync::{Mutex, Semaphore};

use crate::error::{Error, Result};

/// Cache validator per URL: (ETag, Last-Modified).
type Validators = HashMap<String, (Option<String>, Option<String>)>;

/// Kebijakan metode klien.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MethodPolicy {
    /// Hanya GET dan HEAD.
    ReadOnly,
    /// GET/HEAD, ditambah POST untuk path login yang terdaftar.
    LoginOnly,
}

/// Hasil satu permintaan (badan sudah teks; belum diparse).
/// `Debug` manual: badan TIDAK dicetak (panjang saja) — isi halaman
/// tidak boleh bocor lewat log.
#[derive(Clone)]
pub struct Fetched {
    pub url: String,
    pub status: u16,
    pub content_type: Option<String>,
    /// Header `Location` bila respons memiliki pengalihan (probe tanpa ikut).
    pub location: Option<String>,
    /// Header `WWW-Authenticate` (mis. tantangan HTTP Basic pada 401).
    pub www_authenticate: Option<String>,
    pub body: String,
    pub not_modified: bool,
}

impl std::fmt::Debug for Fetched {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Fetched")
            // URL, Location, dan challenge dapat memuat token/query dari server;
            // jangan pernah mencetak nilainya melalui Debug.
            .field("url_present", &!self.url.is_empty())
            .field("status", &self.status)
            .field("content_type", &self.content_type)
            .field("location_present", &self.location.is_some())
            .field("www_authenticate_present", &self.www_authenticate.is_some())
            .field("body_len", &self.body.len())
            .field("not_modified", &self.not_modified)
            .finish_non_exhaustive()
    }
}

impl Fetched {
    pub fn is_html(&self) -> bool {
        self.content_type
            .as_deref()
            .is_some_and(|ct| ct.contains("text/html"))
    }

    pub fn is_json(&self) -> bool {
        self.content_type
            .as_deref()
            .is_some_and(|ct| ct.contains("json"))
    }

    pub fn ok_status(&self) -> bool {
        (200..300).contains(&self.status)
    }
}

/// Hasil satu permintaan berbadan biner (mis. PDF) — teks tidak boleh
/// melewati decode UTF-8 agar byte asli utuh.
#[derive(Clone)]
pub struct FetchedBytes {
    pub url: String,
    pub status: u16,
    pub content_type: Option<String>,
    pub body: Vec<u8>,
    pub not_modified: bool,
}

impl FetchedBytes {
    pub fn ok_status(&self) -> bool {
        (200..300).contains(&self.status)
    }
}

impl std::fmt::Debug for FetchedBytes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FetchedBytes")
            // URL biner juga dapat membawa token atau parameter sesi.
            .field("url_present", &!self.url.is_empty())
            .field("status", &self.status)
            .field("content_type", &self.content_type)
            .field("body_len", &self.body.len())
            .field("not_modified", &self.not_modified)
            .finish_non_exhaustive()
    }
}

/// Hasil kebijakan sebelum badan dibaca.
enum SendOutcome {
    NotModified,
    Response(reqwest::Response),
}

/// Konfigurasi klien — default-nya adalah aturan jaringan proyek.
#[derive(Debug, Clone)]
pub struct ClientConfig {
    pub user_agent: String,
    /// Jarak minimum antar permintaan (default 1100 ms).
    pub min_interval: Duration,
    /// Anggaran permintaan seumur klien (default 60).
    pub budget: usize,
    /// Maksimum permintaan bersamaan (default 2 — aturan aplikasi).
    pub max_concurrent: usize,
    pub timeout: Duration,
    /// Batas waktu sambungan (default8 dtk): jaringan terputus/hitam
    /// gagal cepat sehingga percobaan ulang tak menunggu timeout penuh
    /// (D-032).
    pub connect_timeout: Duration,
    pub max_redirects: u32,
}

impl ClientConfig {
    /// Konfigurasi default dengan User-Agent aplikasi yang diberikan.
    pub fn new(user_agent: impl Into<String>) -> Self {
        Self {
            user_agent: user_agent.into(),
            min_interval: Duration::from_millis(1100),
            budget: 60,
            max_concurrent: 2,
            timeout: Duration::from_secs(30),
            connect_timeout: Duration::from_secs(8),
            max_redirects: 10,
        }
    }
}

/// Klien HTTP sopan (async) untuk satu sesi permintaan.
pub struct RamaClient {
    follow: Client,
    probe: Client,
    config: ClientConfig,
    gate: Semaphore,
    pace: Mutex<Option<Instant>>,
    used: AtomicUsize,
    validators: Mutex<Validators>,
    policy: MethodPolicy,
    allowed_post_paths: Vec<String>,
    /// Kredensial HTTP Basic — hanya header permintaan; tak pernah dicetak.
    basic: Option<(String, String)>,
}

impl RamaClient {
    pub fn new(policy: MethodPolicy, config: ClientConfig) -> Result<Self> {
        let max_redirects = config.max_redirects as usize;
        let follow = Client::builder()
            .user_agent(&config.user_agent)
            .timeout(config.timeout)
            .connect_timeout(config.connect_timeout)
            // HTTP/1.1 saja — kompatibilitas maksimum dengan penyaring
            // jaringan kampus/lama (D-033); beban muatan aplikasi kecil.
            .http1_only()
            // Redirect hanya boleh tetap pada origin yang sama. Ini mencegah
            // URL RAMA yang lolos allowlist mengalihkan kredensial/permintaan
            // ke host lain atau menurunkan HTTPS ke HTTP.
            .redirect(Policy::custom(move |attempt| {
                if attempt.previous().len() > max_redirects {
                    return attempt.error("batas redirect terlampaui");
                }
                match attempt.previous().last() {
                    Some(previous) if same_origin(previous, attempt.url()) => attempt.follow(),
                    _ => attempt.error("redirect lintas origin ditolak"),
                }
            }))
            .build()?;
        let probe = Client::builder()
            .user_agent(&config.user_agent)
            .timeout(config.timeout)
            .connect_timeout(config.connect_timeout)
            .http1_only()
            .redirect(Policy::none())
            .build()?;
        let gate = Semaphore::new(config.max_concurrent.max(1));
        Ok(Self {
            follow,
            probe,
            config,
            gate,
            pace: Mutex::new(None),
            used: AtomicUsize::new(0),
            validators: Mutex::new(HashMap::new()),
            policy,
            allowed_post_paths: vec!["/cgi/users/login".to_string()],
            basic: None,
        })
    }

    /// Lampirkan autentikasi HTTP Basic pada semua permintaan klien ini
    /// (server menjaga `/cgi/users/*` dengan tantangan Basic — D-015).
    pub fn set_basic_auth(&mut self, user: String, pass: String) {
        self.basic = Some((user, pass));
    }

    /// Allowlist metode — diuji unit.
    pub fn allows(&self, method: &Method, path: &str) -> bool {
        match method {
            &Method::GET | &Method::HEAD => true,
            &Method::POST => {
                self.policy == MethodPolicy::LoginOnly
                    && self.allowed_post_paths.iter().any(|p| path == *p)
            }
            _ => false,
        }
    }

    /// Jumlah permintaan yang berhasil dicadangkan dalam anggaran.
    pub fn used(&self) -> usize {
        self.used.load(Ordering::SeqCst)
    }

    /// Cadangkan satu slot anggaran secara atomik agar burst konkurensi
    /// tidak dapat melewati batas sebelum memperoleh semaphore.
    fn charge_budget(&self) -> Result<()> {
        let budget = self.config.budget;
        let mut current = self.used.load(Ordering::SeqCst);
        loop {
            if current >= budget {
                return Err(Error::BudgetExceeded(budget));
            }
            match self.used.compare_exchange_weak(
                current,
                current + 1,
                Ordering::SeqCst,
                Ordering::SeqCst,
            ) {
                Ok(_) => return Ok(()),
                Err(actual) => current = actual,
            }
        }
    }

    /// GET mengikuti pengalihan, dengan cache bersyarat bila validator ada.
    pub async fn get(&self, url: &str) -> Result<Fetched> {
        self.send(Method::GET, url, true, true).await
    }

    /// GET tanpa mengikuti pengalihan (untuk memeriksa 302/401).
    pub async fn get_no_redirect(&self, url: &str) -> Result<Fetched> {
        self.send(Method::GET, url, false, false).await
    }

    /// HEAD tanpa mengikuti pengalihan; badan selalu kosong.
    pub async fn head(&self, url: &str) -> Result<Fetched> {
        self.send(Method::HEAD, url, false, false).await
    }

    /// Kiriman generik; kebijakan metode ditegakkan sebelum jaringan.
    /// Publik agar pengujian integrasi dapat memverifikasi penolakan.
    pub async fn send(
        &self,
        method: Method,
        url: &str,
        follow: bool,
        conditional: bool,
    ) -> Result<Fetched> {
        match self
            .send_response_header(&method, url, follow, conditional, None)
            .await?
        {
            SendOutcome::NotModified => Ok(Fetched {
                url: url.to_string(),
                status: 304,
                content_type: None,
                location: None,
                www_authenticate: None,
                body: String::new(),
                not_modified: true,
            }),
            SendOutcome::Response(resp) => {
                let code = resp.status().as_u16();
                let content_type = header_str(&resp, CONTENT_TYPE);
                let location = header_str(&resp, LOCATION);
                let www_authenticate = header_str(&resp, WWW_AUTHENTICATE);
                let final_url = resp.url().to_string();
                let body = if method == Method::HEAD {
                    String::new()
                } else {
                    resp.text().await?
                };
                Ok(Fetched {
                    url: final_url,
                    status: code,
                    content_type,
                    location,
                    www_authenticate,
                    body,
                    not_modified: false,
                })
            }
        }
    }

    /// GET berbadan biner (mis. PDF/EPUB) — kebijakan sama dengan [`Self::send`].
    pub async fn get_bytes(&self, url: &str) -> Result<FetchedBytes> {
        match self
            .send_response_header(&Method::GET, url, true, true, None)
            .await?
        {
            SendOutcome::NotModified => Ok(FetchedBytes {
                url: url.to_string(),
                status: 304,
                content_type: None,
                body: Vec::new(),
                not_modified: true,
            }),
            SendOutcome::Response(resp) => {
                let code = resp.status().as_u16();
                let content_type = header_str(&resp, CONTENT_TYPE);
                let final_url = resp.url().to_string();
                let body = resp.bytes().await?.to_vec();
                Ok(FetchedBytes {
                    url: final_url,
                    status: code,
                    content_type,
                    body,
                    not_modified: false,
                })
            }
        }
    }

    /// GET berbadan biner **bertahap**: badan dipanggilkan per potongan ke
    /// `tulis` sehingga pemanggil dapat menulisnya ke `.part` seketika —
    /// koneksi yang putus di tengah menyisakan potongan nyata untuk
    /// sambung-ulang (`Range: bytes={offset}-`, §13).
    ///
    /// Mengembalikan `(status, content_type)`. Hanya status 2xx yang
    /// menyentuh `tulis` (416/diteruskan apa adanya). Kebijakan sama
    /// dengan [`Self::get_bytes`] kecuali validator bersyarat dimatikan
    /// (campuran ETag dengan Range tidak didukung server).
    pub async fn get_bytes_to<F>(
        &self,
        url: &str,
        offset: u64,
        tulis: &mut F,
    ) -> Result<(u16, Option<String>)>
    where
        F: FnMut(&[u8]) -> std::io::Result<()>,
    {
        let range = if offset > 0 {
            Some(format!("bytes={offset}-"))
        } else {
            None
        };
        match self
            .send_response_header(&Method::GET, url, true, false, range.as_deref())
            .await?
        {
            SendOutcome::NotModified => Ok((304, None)),
            SendOutcome::Response(mut resp) => {
                let code = resp.status().as_u16();
                let content_type = header_str(&resp, CONTENT_TYPE);
                let expected_range_bytes = if code == 206 {
                    if offset == 0 {
                        return Err(Error::InvalidRangeResponse(url.to_string()));
                    }
                    let content_range = header_str(&resp, CONTENT_RANGE);
                    let expected = content_range
                        .as_deref()
                        .and_then(|value| content_range_length(value, offset))
                        .ok_or_else(|| Error::InvalidRangeResponse(url.to_string()))?;
                    if resp
                        .content_length()
                        .is_some_and(|length| length != expected)
                    {
                        return Err(Error::InvalidRangeResponse(url.to_string()));
                    }
                    Some(expected)
                } else {
                    None
                };
                // Hanya respons penuh awal (200) atau rentang yang mencakup
                // seluruh sisa objek (206 + panjang badan tepat) boleh ditulis.
                if (code == 200 && offset == 0) || expected_range_bytes.is_some() {
                    let mut received = 0u64;
                    while let Some(potongan) = resp.chunk().await? {
                        received = received
                            .checked_add(potongan.len() as u64)
                            .ok_or_else(|| Error::InvalidRangeResponse(url.to_string()))?;
                        if expected_range_bytes.is_some_and(|expected| received > expected) {
                            return Err(Error::InvalidRangeResponse(url.to_string()));
                        }
                        tulis(&potongan)?;
                    }
                    if expected_range_bytes.is_some_and(|expected| received != expected) {
                        return Err(Error::InvalidRangeResponse(url.to_string()));
                    }
                }
                Ok((code, content_type))
            }
        }
    }

    /// Loop kebijakan bersama: allowlist metode → anggaran → gerbang
    /// konkurensi → jarak laju → backoff 429/503 → cache bersyarat.
    ///
    /// `range`: nilai header `Range` (mis. `bytes=512-`) bila diinginkan —
    /// hanya untuk GET biner (resume unduh, §13). Validator bersyarat
    /// dimatikan pemanggil saat memakai Range.
    async fn send_response_header(
        &self,
        method: &Method,
        url: &str,
        follow: bool,
        conditional: bool,
        range: Option<&str>,
    ) -> Result<SendOutcome> {
        let path = path_of(url);
        if !self.allows(method, &path) {
            return Err(Error::MethodNotAllowed(method.to_string()));
        }
        let _permit = self.gate.acquire().await.map_err(|_| Error::GateClosed)?;

        // POST login tidak boleh mengikuti redirect: 307/308 dapat
        // mengulang permintaan POST dan header otorisasi ke path lain pada origin yang sama.
        let client = if follow && (*method == Method::GET || *method == Method::HEAD) {
            &self.follow
        } else {
            &self.probe
        };
        let mut attempt = 0u32;
        // Galat transport (putus, reset, timeout, TLS) =3 kali percobaan
        // dengan backoff — jaringan berfluktuasi tak langsung menjadi
        // galat di layar (D-031). Terpisah dari penghitung 429/503.
        let mut transport = 0u32;
        loop {
            // Setiap percobaan jaringan (termasuk retry transport/429/503)
            // harus memesan anggaran dan mematuhi jarak laju secara atomik.
            self.charge_budget()?;
            self.wait_turn().await;

            let mut req = client.request(method.clone(), url);
            if let Some((user, pass)) = &self.basic {
                req = req.basic_auth(user, Some(pass));
            }
            if let Some(r) = range {
                req = req.header(RANGE, r);
            }
            if conditional {
                let validators = self.validators.lock().await;
                if let Some((etag, last_mod)) = validators.get(url) {
                    if let Some(etag) = etag {
                        req = req.header(IF_NONE_MATCH, etag.clone());
                    }
                    if let Some(last_mod) = last_mod {
                        req = req.header(IF_MODIFIED_SINCE, last_mod.clone());
                    }
                }
            }
            let resp = match req.send().await {
                Ok(r) => r,
                Err(kirim) => {
                    transport += 1;
                    if transport > 2 {
                        return Err(kirim.into());
                    }
                    let jitter = self.used.load(Ordering::SeqCst) as u64;
                    tokio::time::sleep(backoff_duration(transport, None, jitter)).await;
                    continue;
                }
            };
            let code = resp.status().as_u16();

            if code == 429 || code == 503 {
                attempt += 1;
                if attempt > 4 {
                    return Err(Error::HttpStatus {
                        url: url.to_string(),
                        status: code,
                    });
                }
                let retry_after = resp
                    .headers()
                    .get(RETRY_AFTER)
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| v.trim().parse::<u64>().ok());
                let jitter = self.used.load(Ordering::SeqCst) as u64;
                tokio::time::sleep(backoff_duration(attempt, retry_after, jitter)).await;
                continue;
            }

            if code == 304 {
                return Ok(SendOutcome::NotModified);
            }

            if code < 300 {
                let etag = header_str(&resp, ETAG);
                let last_mod = header_str(&resp, LAST_MODIFIED);
                self.validators
                    .lock()
                    .await
                    .insert(url.to_string(), (etag, last_mod));
            }
            return Ok(SendOutcome::Response(resp));
        }
    }

    /// Jarak minimum antar permintaan; tidur di luar kunci mutex.
    async fn wait_turn(&self) {
        loop {
            let wait = {
                let mut pace = self.pace.lock().await;
                match *pace {
                    Some(prev) => {
                        let elapsed = prev.elapsed();
                        if elapsed >= self.config.min_interval {
                            *pace = Some(Instant::now());
                            None
                        } else {
                            Some(self.config.min_interval - elapsed)
                        }
                    }
                    None => {
                        *pace = Some(Instant::now());
                        None
                    }
                }
            };
            match wait {
                None => return,
                Some(duration) => tokio::time::sleep(duration).await,
            }
        }
    }
}

/// Backoff eksponensial dengan jitter, dibatasi 60 detik.
/// `retry_after` (detik dari header) menang bila ada.
pub fn backoff_duration(attempt: u32, retry_after: Option<u64>, jitter: u64) -> Duration {
    let base = match retry_after {
        Some(secs) => secs,
        None => 1u64 << attempt.min(6),
    };
    let spread = base.max(1);
    let with_jitter = base.saturating_add(jitter % spread);
    Duration::from_secs(with_jitter.min(60))
}

fn content_range_length(value: &str, expected_start: u64) -> Option<u64> {
    let value = value.strip_prefix("bytes ")?;
    let (range, total) = value.split_once('/')?;
    let (start, end) = range.split_once('-')?;
    let start = start.parse::<u64>().ok()?;
    let end = end.parse::<u64>().ok()?;
    let total = total.parse::<u64>().ok()?;
    if start != expected_start || end < start || end.checked_add(1) != Some(total) {
        return None;
    }
    end.checked_sub(start)?.checked_add(1)
}

fn same_origin(previous: &reqwest::Url, next: &reqwest::Url) -> bool {
    previous.scheme() == next.scheme()
        && previous.host_str() == next.host_str()
        && previous.port_or_known_default() == next.port_or_known_default()
        && previous.username().is_empty()
        && previous.password().is_none()
        && next.username().is_empty()
        && next.password().is_none()
}

fn header_str(resp: &reqwest::Response, name: reqwest::header::HeaderName) -> Option<String> {
    resp.headers()
        .get(name)
        .and_then(|v| v.to_str().ok())
        .map(str::to_string)
}

fn path_of(url: &str) -> String {
    match url.split_once("://") {
        Some((_, rest)) => match rest.find('/') {
            Some(idx) => rest[idx..].to_string(),
            None => "/".to_string(),
        },
        None => url.to_string(),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use std::sync::Arc;

    fn client(policy: MethodPolicy) -> Result<RamaClient> {
        RamaClient::new(policy, ClientConfig::new("TestUA/0.0"))
    }

    #[test]
    fn debug_respons_tidak_mencetak_url_atau_header_yang_mungkin_rahasia() {
        let fetched = Fetched {
            url: "https://rama.unimal.ac.id/file.pdf?token=RAHASIA".to_string(),
            status: 302,
            content_type: Some("text/html".to_string()),
            location: Some("/login?session=RAHASIA".to_string()),
            www_authenticate: Some("Basic realm=RAHASIA".to_string()),
            body: "ISI-RAHASIA".to_string(),
            not_modified: false,
        };
        let debug = format!("{fetched:?}");
        assert!(!debug.contains("RAHASIA"));
        assert!(!debug.contains("token="));
        assert!(!debug.contains("ISI-RAHASIA"));
        assert!(debug.contains("body_len"));
        assert!(debug.contains("url_present"));

        let bytes = FetchedBytes {
            url: "https://rama.unimal.ac.id/file.pdf?token=RAHASIA".to_string(),
            status: 200,
            content_type: Some("application/pdf".to_string()),
            body: b"ISI-RAHASIA".to_vec(),
            not_modified: false,
        };
        let debug_bytes = format!("{bytes:?}");
        assert!(!debug_bytes.contains("RAHASIA"));
        assert!(!debug_bytes.contains("token="));
        assert!(debug_bytes.contains("body_len"));
    }

    #[test]
    fn anggaran_tidak_dapat_dilewati_oleh_pemanggil_serentak() {
        let mut config = ClientConfig::new("TestUA/0.0");
        config.budget = 10;
        let client = Arc::new(RamaClient::new(MethodPolicy::ReadOnly, config).unwrap());
        let workers: Vec<_> = (0..64)
            .map(|_| {
                let client = Arc::clone(&client);
                std::thread::spawn(move || client.charge_budget().is_ok())
            })
            .collect();
        let admitted = workers
            .into_iter()
            .map(|worker| worker.join().unwrap())
            .filter(|accepted| *accepted)
            .count();
        assert_eq!(admitted, 10);
        assert_eq!(client.used(), 10);
        assert!(matches!(
            client.charge_budget(),
            Err(Error::BudgetExceeded(10))
        ));
    }

    #[test]
    fn allowlist_readonly_hanya_get_head() -> Result<()> {
        let c = client(MethodPolicy::ReadOnly)?;
        assert!(c.allows(&Method::GET, "/"));
        assert!(c.allows(&Method::HEAD, "/id/eprint/1"));
        assert!(!c.allows(&Method::POST, "/cgi/users/login"));
        assert!(!c.allows(&Method::DELETE, "/id/eprint/1"));
        assert!(!c.allows(&Method::PUT, "/cgi/users/home"));
        Ok(())
    }

    #[test]
    fn allowlist_loginonly_post_hanya_path_login() -> Result<()> {
        let c = client(MethodPolicy::LoginOnly)?;
        assert!(c.allows(&Method::POST, "/cgi/users/login"));
        assert!(!c.allows(&Method::POST, "/cgi/users/home"));
        assert!(!c.allows(&Method::POST, "/id/eprint/1"));
        assert!(c.allows(&Method::GET, "/cgi/search/simple"));
        Ok(())
    }

    #[test]
    fn config_default_mematuhi_aturan_jaringan() {
        let cfg = ClientConfig::new("UA/1.0");
        assert_eq!(cfg.min_interval, Duration::from_millis(1100));
        assert_eq!(cfg.max_concurrent, 2);
        assert_eq!(cfg.budget, 60);
        assert_eq!(cfg.max_redirects, 10);
        assert_eq!(cfg.connect_timeout, Duration::from_secs(8));
    }

    #[test]
    fn backoff_menghormati_retry_after_dan_batas() {
        assert_eq!(backoff_duration(1, Some(7), 0), Duration::from_secs(7));
        assert_eq!(backoff_duration(3, None, 0), Duration::from_secs(8));
        let with_jitter = backoff_duration(2, None, 3);
        assert!(with_jitter >= Duration::from_secs(4));
        assert!(with_jitter <= Duration::from_secs(7));
        assert_eq!(backoff_duration(9, Some(999), 0), Duration::from_secs(60));
    }

    #[test]
    fn redirect_hanya_diizinkan_pada_origin_yang_sama() {
        let asal = reqwest::Url::parse("https://rama.unimal.ac.id/cgi/search").unwrap();
        let path_sama = reqwest::Url::parse("https://rama.unimal.ac.id/cgi/detail").unwrap();
        let host_lain = reqwest::Url::parse("https://evil.example/cgi/detail").unwrap();
        let downgrade = reqwest::Url::parse("http://rama.unimal.ac.id/cgi/detail").unwrap();
        let port_lain = reqwest::Url::parse("https://rama.unimal.ac.id:8443/cgi/detail").unwrap();
        let userinfo = reqwest::Url::parse("https://user@rama.unimal.ac.id/cgi/detail").unwrap();
        assert!(same_origin(&asal, &path_sama));
        assert!(!same_origin(&asal, &host_lain));
        assert!(!same_origin(&asal, &downgrade));
        assert!(!same_origin(&asal, &port_lain));
        assert!(!same_origin(&asal, &userinfo));
    }

    #[test]
    fn content_range_harus_dimulai_dari_offset_yang_diminta() {
        assert_eq!(content_range_length("bytes 3-5/6", 3), Some(3));
        assert_eq!(content_range_length("bytes 3-5/*", 3), None);
        assert_eq!(content_range_length("bytes 3-4/6", 3), None);
        assert_eq!(content_range_length("bytes 2-5/6", 3), None);
        assert_eq!(content_range_length("bytes 3-2/6", 3), None);
        assert_eq!(content_range_length("items 3-5/6", 3), None);
        assert_eq!(content_range_length("bytes 3-5/5", 3), None);
    }

    #[test]
    fn path_of_memotong_skema() {
        assert_eq!(
            path_of("https://rama.unimal.ac.id/cgi/oai2?verb=Identify"),
            "/cgi/oai2?verb=Identify"
        );
        assert_eq!(path_of("https://example.test"), "/");
    }
}
