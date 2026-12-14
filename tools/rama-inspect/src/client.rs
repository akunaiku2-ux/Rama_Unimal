//! Klien HTTP sopan: allowlist metode (GET/HEAD; POST hanya login),
//! jarak minimum antar-permintaan, backoff dengan jitter pada 429/503
//! (menghormati `Retry-After`), cache bersyarat ETag/Last-Modified,
//! dan anggaran permintaan sebagai jaring pengaman anti-crawling.

use std::collections::HashMap;
use std::io::Read;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use reqwest::blocking::{Client, RequestBuilder, Response};
use reqwest::header::{
    CONTENT_LENGTH, CONTENT_TYPE, ETAG, IF_MODIFIED_SINCE, IF_NONE_MATCH, LAST_MODIFIED, LOCATION,
    RANGE, RETRY_AFTER, SET_COOKIE, WWW_AUTHENTICATE,
};
use reqwest::redirect::Policy;
use reqwest::Method;

use crate::error::{Error, Result};

/// Kebijakan metode klien.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MethodPolicy {
    /// Hanya GET dan HEAD.
    ReadOnly,
    /// GET/HEAD, ditambah POST untuk path login yang terdaftar.
    LoginOnly,
}

/// Hasil satu permintaan (badan sudah berbentuk teks; belum disanitasi).
pub struct Fetched {
    pub url: String,
    pub status: u16,
    pub content_type: Option<String>,
    /// Header `Location` bila respons memiliki pengalihan (probe tanpa ikut).
    pub location: Option<String>,
    /// Header `WWW-Authenticate` (mis. tantangan HTTP Basic pada 401).
    pub www_authenticate: Option<String>,
    pub cookie_names: Vec<String>,
    pub content_length: Option<u64>,
    pub body: String,
    pub not_modified: bool,
}

pub struct FileProbe {
    pub status: u16,
    pub content_type: Option<String>,
    pub content_length: Option<u64>,
    pub location: Option<String>,
    pub cookie_names: Vec<String>,
    pub basic_challenge: bool,
    pub pdf_magic: bool,
    pub login_marker: bool,
}

static LOGIN_POST_USED: AtomicBool = AtomicBool::new(false);
static GLOBAL_REQUEST: Mutex<Option<Instant>> = Mutex::new(None);

fn claim_login(gate: &AtomicBool) -> bool {
    gate.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_ok()
}

fn claim_budget(counter: &AtomicUsize, budget: usize) -> bool {
    let mut used = counter.load(Ordering::SeqCst);
    while used < budget {
        match counter.compare_exchange(used, used + 1, Ordering::SeqCst, Ordering::SeqCst) {
            Ok(_) => return true,
            Err(actual) => used = actual,
        }
    }
    false
}

fn cookie_names(response: &Response) -> Vec<String> {
    response
        .headers()
        .get_all(SET_COOKIE)
        .iter()
        .filter_map(|value| {
            let text = value.to_str().ok()?;
            rama_sanitize::safe_cookie_name(text.split('=').next()?.trim())
        })
        .collect()
}

fn content_length(response: &Response) -> Option<u64> {
    response
        .headers()
        .get(CONTENT_LENGTH)?
        .to_str()
        .ok()?
        .parse()
        .ok()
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

pub struct InspectClient {
    follow: Client,
    probe: Client,
    policy: MethodPolicy,
    allowed_post_paths: Vec<String>,
    min_interval: Duration,
    last_request: Option<Instant>,
    budget: usize,
    budget_used: Arc<AtomicUsize>,
    used: usize,
    validators: HashMap<String, (Option<String>, Option<String>)>,
    /// Kredensial HTTP Basic — hanya untuk mode auth; dilampirkan sebagai
    /// header permintaan dan tidak pernah dicetak maupun disimpan di laporan.
    basic: Option<(String, String)>,
    basic_origin: Option<reqwest::Url>,
}

impl InspectClient {
    pub fn new(policy: MethodPolicy, user_agent: &str, budget: usize) -> Result<Self> {
        let follow = Client::builder()
            .user_agent(user_agent)
            .timeout(Duration::from_secs(30))
            .redirect(Policy::none())
            .build()?;
        let probe = Client::builder()
            .user_agent(user_agent)
            .timeout(Duration::from_secs(30))
            .redirect(Policy::none())
            .build()?;
        Ok(Self {
            follow,
            probe,
            policy,
            allowed_post_paths: vec!["/cgi/users/login".to_string()],
            min_interval: Duration::from_millis(1100),
            last_request: None,
            budget,
            budget_used: Arc::new(AtomicUsize::new(0)),
            used: 0,
            validators: HashMap::new(),
            basic: None,
            basic_origin: None,
        })
    }

    pub fn new_shared(&self, policy: MethodPolicy, user_agent: &str) -> Result<Self> {
        let mut client = Self::new(policy, user_agent, self.budget)?;
        client.budget_used = Arc::clone(&self.budget_used);
        Ok(client)
    }

    /// Lampirkan autentikasi HTTP Basic hanya pada origin yang sama
    /// (server menjaga `/cgi/users/*` dengan tantangan Basic).
    pub fn set_basic_auth(&mut self, user: String, pass: String, base: &str) {
        self.basic_origin = reqwest::Url::parse(base).ok();
        self.basic = Some((user, pass));
    }

    fn authorize(&self, request: RequestBuilder, url: &str) -> RequestBuilder {
        match (&self.basic, &self.basic_origin) {
            (Some((user, pass)), Some(origin)) if same_origin(origin, url) => {
                request.basic_auth(user, Some(pass))
            }
            _ => request,
        }
    }

    /// Allowlist metode — diuji unit di bawah.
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

    pub fn used(&self) -> usize {
        self.used
    }

    fn wait_turn(&mut self) -> Result<()> {
        if self.used >= self.budget || !claim_budget(&self.budget_used, self.budget) {
            return Err(Error::BudgetExceeded(self.budget));
        }
        let mut global = GLOBAL_REQUEST
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let latest = match (self.last_request, *global) {
            (Some(local), Some(shared)) => Some(local.max(shared)),
            (local, shared) => local.or(shared),
        };
        if let Some(prev) = latest {
            let elapsed = prev.elapsed();
            if elapsed < self.min_interval {
                std::thread::sleep(self.min_interval - elapsed);
            }
        }
        let now = Instant::now();
        self.last_request = Some(now);
        *global = Some(now);
        self.used += 1;
        Ok(())
    }

    pub fn get(&mut self, url: &str) -> Result<Fetched> {
        self.request(Method::GET, url, true)
    }

    pub fn get_no_redirect(&mut self, url: &str) -> Result<Fetched> {
        let client = self.probe.clone();
        self.request_with(&client, Method::GET, url, false)
    }

    /// Baca paling banyak 5 byte PDF atau 4096 byte penanda HTML; tidak pernah disimpan.
    pub fn probe_file(&mut self, url: &str) -> Result<FileProbe> {
        self.wait_turn()?;
        let mut attempt = 0u32;
        let mut response = loop {
            let request = self.authorize(self.probe.get(url).header(RANGE, "bytes=0-4095"), url);
            let response = request.send()?;
            let code = response.status().as_u16();
            if matches!(code, 429 | 503) && attempt < 4 {
                attempt += 1;
                let retry = response
                    .headers()
                    .get(RETRY_AFTER)
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| v.trim().parse::<u64>().ok());
                std::thread::sleep(backoff_duration(attempt, retry, self.used as u64));
                self.wait_turn()?;
                continue;
            }
            break response;
        };
        let status = response.status().as_u16();
        let content_type = header_str(&response, CONTENT_TYPE);
        let content_length = content_length(&response);
        let location = header_str(&response, LOCATION);
        let cookie_names = cookie_names(&response);
        let basic_challenge = header_str(&response, WWW_AUTHENTICATE)
            .is_some_and(|value| value.to_ascii_lowercase().starts_with("basic"));
        let mut bytes = Vec::new();
        if !(300..400).contains(&status) {
            let limit = if content_type
                .as_deref()
                .is_some_and(|v| v.to_ascii_lowercase().contains("text/html"))
            {
                4096
            } else {
                5
            };
            response.by_ref().take(limit).read_to_end(&mut bytes)?;
        }
        let lower = String::from_utf8_lossy(&bytes).to_ascii_lowercase();
        Ok(FileProbe {
            status,
            content_type,
            content_length,
            location,
            cookie_names,
            basic_challenge,
            pdf_magic: bytes.starts_with(b"%PDF-"),
            login_marker: lower.contains("<form")
                && (lower.contains("login")
                    || lower.contains("sign in")
                    || lower.contains("masuk")),
        })
    }

    /// Permintaan tanpa mengikuti pengalihan — untuk memeriksa perilaku
    /// berkas terbatas (status 302/401/403 + lokasi tujuan).
    pub fn probe(&mut self, url: &str) -> Result<Fetched> {
        let client = self.probe.clone();
        self.request_with(&client, Method::HEAD, url, false)
    }

    /// GET tanpa mengikuti pengalihan; badan dibuang (hanya status/headers).
    pub fn probe_get(&mut self, url: &str) -> Result<Fetched> {
        let mut fetched = {
            let client = self.probe.clone();
            self.request_with(&client, Method::GET, url, false)?
        };
        fetched.body.clear();
        Ok(fetched)
    }

    fn request(&mut self, method: Method, url: &str, conditional: bool) -> Result<Fetched> {
        let follow = self.follow.clone();
        self.request_with(&follow, method, url, conditional)
    }

    fn request_with(
        &mut self,
        client: &Client,
        method: Method,
        url: &str,
        conditional: bool,
    ) -> Result<Fetched> {
        let path = path_of(url);
        if !self.allows(&method, &path) {
            return Err(Error::MethodNotAllowed(method.to_string()));
        }
        self.wait_turn()?;

        let mut attempt = 0u32;
        let mut redirects = 0u32;
        let mut current = url.to_string();
        loop {
            let mut req = self.authorize(client.request(method.clone(), &current), &current);
            if let Some((etag, last_mod)) = self.validators.get(&current).filter(|_| conditional) {
                if let Some(etag) = etag {
                    req = req.header(IF_NONE_MATCH, etag.clone());
                }
                if let Some(last_mod) = last_mod {
                    req = req.header(IF_MODIFIED_SINCE, last_mod.clone());
                }
            }
            let resp = req.send()?;
            let status = resp.status();
            let code = status.as_u16();

            if code == 429 || code == 503 {
                if method != Method::GET {
                    return Err(Error::HttpStatus {
                        url: url.to_string(),
                        status: code,
                    });
                }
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
                let jitter = self.used as u64; // deterministik dan berbeda tiap permintaan
                std::thread::sleep(backoff_duration(attempt, retry_after, jitter));
                self.wait_turn()?;
                continue;
            }

            if code == 304 {
                return Ok(Fetched {
                    url: current.clone(),
                    status: 304,
                    content_type: None,
                    location: None,
                    www_authenticate: None,
                    cookie_names: Vec::new(),
                    content_length: None,
                    body: String::new(),
                    not_modified: true,
                });
            }

            let etag = header_str(&resp, ETAG);
            let last_mod = header_str(&resp, LAST_MODIFIED);
            let content_type = header_str(&resp, CONTENT_TYPE);
            let location = header_str(&resp, LOCATION);
            let www_authenticate = header_str(&resp, WWW_AUTHENTICATE);
            let cookie_names = cookie_names(&resp);
            let content_length = content_length(&resp);
            let final_url = resp.url().to_string();
            if let Some(target) = location
                .as_deref()
                .filter(|_| {
                    conditional
                        && method == Method::GET
                        && matches!(code, 301 | 302 | 303 | 307 | 308)
                        && redirects < 10
                })
                .and_then(|value| redirect_target(&current, value))
            {
                redirects += 1;
                current = target;
                self.wait_turn()?;
                continue;
            }
            let body = if method == Method::HEAD {
                String::new()
            } else {
                resp.text()?
            };
            if code < 300 {
                self.validators.insert(current.clone(), (etag, last_mod));
            }
            return Ok(Fetched {
                url: final_url,
                status: code,
                content_type,
                location,
                www_authenticate,
                cookie_names,
                content_length,
                body,
                not_modified: false,
            });
        }
    }

    /// POST formulir (hanya untuk path yang diizinkan kebijakan).
    /// Dipertahankan sebagai satu-satunya jalur POST yang diizinkan kebijakan
    /// meski server RAMA kini terautentikasi lewat HTTP Basic tanpa formulir.
    #[allow(dead_code)]
    pub fn post_form(&mut self, url: &str, fields: &[(&str, String)]) -> Result<Fetched> {
        let path = path_of(url);
        if !self.allows(&Method::POST, &path) || !verified_login_url(url) {
            return Err(Error::MethodNotAllowed(format!("POST {path}")));
        }
        self.wait_turn()?;
        if !claim_login(&LOGIN_POST_USED) {
            return Err(Error::MethodNotAllowed(
                "POST login sudah dipakai".to_string(),
            ));
        }
        let encoded = form_encode(fields);
        let builder = self.authorize(
            self.probe
                .post(url)
                .header(CONTENT_TYPE, "application/x-www-form-urlencoded"),
            url,
        );
        let resp = builder.body(encoded).send()?;
        let status = resp.status().as_u16();
        if status == 429 || status == 503 {
            return Err(Error::HttpStatus {
                url: url.to_string(),
                status,
            });
        }
        let content_type = header_str(&resp, CONTENT_TYPE);
        let location = header_str(&resp, LOCATION);
        let www_authenticate = header_str(&resp, WWW_AUTHENTICATE);
        let cookie_names = cookie_names(&resp);
        let content_length = content_length(&resp);
        let final_url = resp.url().to_string();
        let body = resp.text()?;
        Ok(Fetched {
            url: final_url,
            status,
            content_type,
            location,
            www_authenticate,
            cookie_names,
            content_length,
            body,
            not_modified: false,
        })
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

fn same_origin(origin: &reqwest::Url, url: &str) -> bool {
    reqwest::Url::parse(url).is_ok_and(|target| {
        target.username().is_empty()
            && target.password().is_none()
            && target.scheme() == origin.scheme()
            && target.host_str() == origin.host_str()
            && target.port() == origin.port()
    })
}

fn redirect_target(current: &str, location: &str) -> Option<String> {
    let base = reqwest::Url::parse(current).ok()?;
    let target = base.join(location).ok()?;
    if !same_origin(&base, target.as_str())
        || !target.username().is_empty()
        || target.password().is_some()
    {
        return None;
    }
    Some(target.to_string())
}

fn verified_login_url(url: &str) -> bool {
    let Ok(parsed) = reqwest::Url::parse(url) else {
        return false;
    };
    parsed.scheme() == "https"
        && parsed.host_str() == Some("rama.unimal.ac.id")
        && parsed.port().is_none()
        && parsed.username().is_empty()
        && parsed.password().is_none()
        && parsed.path() == "/cgi/users/login"
        && parsed.query().is_none()
        && parsed.fragment().is_none()
}

fn header_str(resp: &Response, name: reqwest::header::HeaderName) -> Option<String> {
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

/// Pengkodean `application/x-www-form-urlencoded` tanpa dependensi tambahan.
pub fn form_encode(fields: &[(&str, String)]) -> String {
    let mut out = String::new();
    for (key, value) in fields {
        if !out.is_empty() {
            out.push('&');
        }
        out.push_str(&percent_encode(key, false));
        out.push('=');
        out.push_str(&percent_encode(value, true));
    }
    out
}

fn percent_encode(value: &str, space_as_plus: bool) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'*' | b'-' | b'.' | b'_' => {
                out.push(byte as char);
            }
            b' ' if space_as_plus => out.push('+'),
            _ => {
                out.push('%');
                out.push_str(&format!("{byte:02X}"));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    fn client(policy: MethodPolicy) -> Result<InspectClient> {
        InspectClient::new(policy, "TestUA/0.0", 10)
    }

    #[test]
    fn allowlist_readonly_hanya_get_head() -> crate::error::Result<()> {
        let c = client(MethodPolicy::ReadOnly)?;
        assert!(c.allows(&Method::GET, "/"));
        assert!(c.allows(&Method::HEAD, "/id/eprint/1"));
        assert!(!c.allows(&Method::POST, "/cgi/users/login"));
        assert!(!c.allows(&Method::DELETE, "/id/eprint/1"));
        assert!(!c.allows(&Method::PUT, "/cgi/users/home"));
        Ok(())
    }

    #[test]
    fn allowlist_loginonly_post_hanya_path_login() -> crate::error::Result<()> {
        let c = client(MethodPolicy::LoginOnly)?;
        assert!(c.allows(&Method::POST, "/cgi/users/login"));
        assert!(!c.allows(&Method::POST, "/cgi/users/home"));
        assert!(!c.allows(&Method::POST, "/id/eprint/1"));
        assert!(c.allows(&Method::GET, "/cgi/search/simple"));
        Ok(())
    }

    #[test]
    fn post_login_hanya_satu_per_proses() {
        let gate = AtomicBool::new(false);
        assert!(claim_login(&gate));
        assert!(!claim_login(&gate));
        assert!(verified_login_url(
            "https://rama.unimal.ac.id/cgi/users/login"
        ));
        assert!(!verified_login_url("https://contoh.test/cgi/users/login"));
        assert!(!verified_login_url(
            "http://rama.unimal.ac.id/cgi/users/login"
        ));
    }

    #[test]
    fn pengalihan_hanya_origin_sama() {
        let base = reqwest::Url::parse("https://rama.unimal.ac.id/").unwrap();
        assert!(same_origin(
            &base,
            "https://rama.unimal.ac.id/cgi/users/home"
        ));
        assert!(!same_origin(&base, "https://other.test/cgi/users/home"));
        assert_eq!(
            redirect_target(base.as_str(), "/cgi/users/home").as_deref(),
            Some("https://rama.unimal.ac.id/cgi/users/home")
        );
        assert!(redirect_target(base.as_str(), "https://other.test/").is_none());
    }

    #[test]
    fn anggaran_dibagi_antar_klien() -> crate::error::Result<()> {
        let mut a = InspectClient::new(MethodPolicy::ReadOnly, "TestUA/0.0", 2)?;
        let mut b = a.new_shared(MethodPolicy::LoginOnly, "TestUA/0.0")?;
        a.min_interval = Duration::ZERO;
        b.min_interval = Duration::ZERO;
        a.wait_turn()?;
        b.wait_turn()?;
        assert!(matches!(a.wait_turn(), Err(Error::BudgetExceeded(2))));
        assert_eq!(a.used(), 1);
        assert_eq!(b.used(), 1);
        Ok(())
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
    fn form_encode_spasi_dan_karakter_khusus() {
        let fields = [("q", "a b".to_string()), ("x", "1&2".to_string())];
        assert_eq!(form_encode(&fields), "q=a+b&x=1%262");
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
