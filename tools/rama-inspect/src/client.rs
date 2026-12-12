//! Klien HTTP sopan: allowlist metode (GET/HEAD; POST hanya login),
//! jarak minimum antar-permintaan, backoff dengan jitter pada 429/503
//! (menghormati `Retry-After`), cache bersyarat ETag/Last-Modified,
//! dan anggaran permintaan sebagai jaring pengaman anti-crawling.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use reqwest::blocking::{Client, Response};
use reqwest::header::{
    CONTENT_TYPE, ETAG, IF_MODIFIED_SINCE, IF_NONE_MATCH, LAST_MODIFIED, LOCATION, RETRY_AFTER,
    WWW_AUTHENTICATE,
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
    pub body: String,
    pub not_modified: bool,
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
    used: usize,
    validators: HashMap<String, (Option<String>, Option<String>)>,
    /// Kredensial HTTP Basic — hanya untuk mode auth; dilampirkan sebagai
    /// header permintaan dan tidak pernah dicetak maupun disimpan di laporan.
    basic: Option<(String, String)>,
}

impl InspectClient {
    pub fn new(policy: MethodPolicy, user_agent: &str, budget: usize) -> Result<Self> {
        let follow = Client::builder()
            .user_agent(user_agent)
            .timeout(Duration::from_secs(30))
            .redirect(Policy::limited(10))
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
            used: 0,
            validators: HashMap::new(),
            basic: None,
        })
    }

    /// Lampirkan autentikasi HTTP Basic pada semua permintaan klien ini
    /// (server menjaga `/cgi/users/*` dengan tantangan Basic).
    pub fn set_basic_auth(&mut self, user: String, pass: String) {
        self.basic = Some((user, pass));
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
        if self.used >= self.budget {
            return Err(Error::BudgetExceeded(self.budget));
        }
        if let Some(prev) = self.last_request {
            let elapsed = prev.elapsed();
            if elapsed < self.min_interval {
                std::thread::sleep(self.min_interval - elapsed);
            }
        }
        self.last_request = Some(Instant::now());
        self.used += 1;
        Ok(())
    }

    pub fn get(&mut self, url: &str) -> Result<Fetched> {
        self.request(Method::GET, url, true)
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
        loop {
            let mut req = client.request(method.clone(), url);
            if let Some((user, pass)) = &self.basic {
                req = req.basic_auth(user, Some(pass));
            }
            if conditional {
                if let Some((etag, last_mod)) = self.validators.get(url) {
                    if let Some(etag) = etag {
                        req = req.header(IF_NONE_MATCH, etag.clone());
                    }
                    if let Some(last_mod) = last_mod {
                        req = req.header(IF_MODIFIED_SINCE, last_mod.clone());
                    }
                }
            }
            let resp = req.send()?;
            let status = resp.status();
            let code = status.as_u16();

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
                let jitter = self.used as u64; // deterministik dan berbeda tiap permintaan
                std::thread::sleep(backoff_duration(attempt, retry_after, jitter));
                continue;
            }

            if code == 304 {
                return Ok(Fetched {
                    url: url.to_string(),
                    status: 304,
                    content_type: None,
                    location: None,
                    www_authenticate: None,
                    body: String::new(),
                    not_modified: true,
                });
            }

            let etag = header_str(&resp, ETAG);
            let last_mod = header_str(&resp, LAST_MODIFIED);
            let content_type = header_str(&resp, CONTENT_TYPE);
            let location = header_str(&resp, LOCATION);
            let www_authenticate = header_str(&resp, WWW_AUTHENTICATE);
            let final_url = resp.url().to_string();
            let body = if method == Method::HEAD {
                String::new()
            } else {
                resp.text()?
            };
            if code < 300 {
                self.validators.insert(url.to_string(), (etag, last_mod));
            }
            return Ok(Fetched {
                url: final_url,
                status: code,
                content_type,
                location,
                www_authenticate,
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
        if !self.allows(&Method::POST, &path) {
            return Err(Error::MethodNotAllowed(format!("POST {path}")));
        }
        self.wait_turn()?;
        let encoded = form_encode(fields);
        let mut builder = self
            .follow
            .post(url)
            .header(CONTENT_TYPE, "application/x-www-form-urlencoded");
        if let Some((user, pass)) = &self.basic {
            builder = builder.basic_auth(user, Some(pass));
        }
        let resp = builder.body(encoded).send()?;
        let status = resp.status().as_u16();
        let content_type = header_str(&resp, CONTENT_TYPE);
        let location = header_str(&resp, LOCATION);
        let www_authenticate = header_str(&resp, WWW_AUTHENTICATE);
        let final_url = resp.url().to_string();
        let body = resp.text()?;
        Ok(Fetched {
            url: final_url,
            status,
            content_type,
            location,
            www_authenticate,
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
