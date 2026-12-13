//! Permukaan FFI (UniFFI) antara inti Rust dan aplikasi Android.
//!
//! Aturan:
//! - Tidak ada `panic` yang boleh melintasi batas FFI; setiap kegagalan
//!   dikembalikan sebagai error bertipe (`uniffi::Error`).
//! - DTO yang diekspor harus sederhana (lihat docs/ARCHITECTURE.md).
//! - Unduhan hanya lewat klien sopan `rama-http` (UA, laju, anggaran,
//!   allowlist metode) dan **hanya ke host RAMA** (allowlist ketat).

use std::path::Path;
use std::sync::OnceLock;

use rama_download::Downloaded;
use rama_http::{ClientConfig, MethodPolicy, RamaClient};
use rama_types::CORE_VERSION;

/// Mengembalikan versi semantik inti Rust, mis. "0.1.0".
#[uniffi::export]
pub fn core_version() -> String {
    CORE_VERSION.to_owned()
}

/// Galat FFI — varian satuan agar aman melintasi batas UniFFI.
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum FfiError {
    #[error("URL tidak diizinkan (hanya https://rama.unimal.ac.id/)")]
    UrlNotAllowed,
    #[error("permintaan jaringan gagal")]
    Network,
    #[error("IO berkas gagal")]
    Io,
    #[error("server membalas penolakan")]
    HttpStatus,
    #[error("anggaran permintaan habis")]
    Budget,
    #[error("klien HTTP tidak siap")]
    Internal,
}

impl From<rama_http::Error> for FfiError {
    fn from(err: rama_http::Error) -> Self {
        match err {
            rama_http::Error::Http(_) | rama_http::Error::GateClosed => FfiError::Network,
            rama_http::Error::Io(_) => FfiError::Io,
            rama_http::Error::MethodNotAllowed(_) => FfiError::Network,
            rama_http::Error::BudgetExceeded(_) => FfiError::Budget,
            rama_http::Error::HttpStatus { .. } => FfiError::HttpStatus,
        }
    }
}

impl From<rama_download::Error> for FfiError {
    fn from(err: rama_download::Error) -> Self {
        match err {
            rama_download::Error::Http(e) => e.into(),
            rama_download::Error::Io(_) => FfiError::Io,
            rama_download::Error::HttpStatus(_) => FfiError::HttpStatus,
        }
    }
}

/// Hasil unduhan yang berhasil (DTO sederhana untuk Kotlin).
#[derive(Debug, Clone, uniffi::Record)]
pub struct DownloadedDoc {
    pub path: String,
    pub bytes: u64,
    pub content_type: Option<String>,
}

/// Klien sopan proses-satu: dibangun sekali, dipakai semua unduhan
/// (maks. 2 permintaan bersamaan & jarak laju dipegang `rama-http`).
fn klien() -> Result<&'static RamaClient, FfiError> {
    static KLIEN: OnceLock<std::result::Result<RamaClient, ()>> = OnceLock::new();
    let init = KLIEN.get_or_init(|| {
        let config = ClientConfig::new(format!(
            "RamaUnimalMobile/{} (+{}; klien tidak resmi)",
            env!("CARGO_PKG_VERSION"),
            env!("CARGO_PKG_REPOSITORY")
        ));
        RamaClient::new(MethodPolicy::ReadOnly, config).map_err(|_| ())
    });
    init.as_ref().map_err(|_| FfiError::Internal)
}

/// Allowlist host unduhan: hanya RAMA (HTTPS). Pada uji unit diizinkan
/// juga server lokal in-process (`cfg!(test)`).
fn url_diizinkan(url: &str) -> bool {
    if cfg!(test) {
        return url.starts_with("https://rama.unimal.ac.id/")
            || url.starts_with("http://127.0.0.1");
    }
    url.starts_with("https://rama.unimal.ac.id/")
}

/// Unduh satu berkas (mis. PDF) ke `dest_path` — GET sopan, tulis atomik.
/// Hanya host `https://rama.unimal.ac.id/` yang diizinkan.
#[uniffi::export]
pub async fn download_document(url: String, dest_path: String) -> Result<DownloadedDoc, FfiError> {
    if !url_diizinkan(&url) {
        return Err(FfiError::UrlNotAllowed);
    }
    let klien = klien()?;
    let dest = Path::new(&dest_path);
    let hasil: Downloaded = rama_download::download(klien, &url, dest).await?;
    Ok(DownloadedDoc {
        path: hasil.path.to_string_lossy().into_owned(),
        bytes: hasil.bytes,
        content_type: hasil.content_type,
    })
}

/// Tautan navigasi dashboard (label + href) untuk UI Kotlin — baca-saja.
#[derive(Debug, Clone, uniffi::Record)]
pub struct DashboardLink {
    pub label: String,
    pub href: String,
}

/// Hasil login dashboard (DTO sederhana untuk Kotlin).
/// `reason` berisi data, bukan nama exception UniFFI: `""` bila `ok`,
/// atau salah satu `"auth" | "network" | "budget" | "internal"`.
#[derive(Debug, Clone, uniffi::Record)]
pub struct LoginOutcome {
    pub ok: bool,
    pub reason: String,
    pub links: Vec<DashboardLink>,
}

impl From<rama_auth::Error> for FfiError {
    fn from(err: rama_auth::Error) -> Self {
        match err {
            rama_auth::Error::Http(e) => e.into(),
        }
    }
}

/// URL dashboard akun (konstan — UI tidak pernah memberi URL, jadi
/// allowlist host tidak relevan untuk alur ini).
const DASHBOARD_URL: &str = "https://rama.unimal.ac.id/cgi/users/home";

/// Klien login sesi-satu: kredensial hanya menempel pada klien ini dan
/// hidup selama satu panggilan `login_dashboard` — tidak pernah disimpan
/// di klien bersama `klien()` dan tidak pernah dicetak.
fn klien_login() -> Result<RamaClient, FfiError> {
    let config = ClientConfig::new(format!(
        "RamaUnimalMobile/{} (+{}; klien tidak resmi)",
        env!("CARGO_PKG_VERSION"),
        env!("CARGO_PKG_REPOSITORY")
    ));
    RamaClient::new(MethodPolicy::LoginOnly, config).map_err(|_| FfiError::Internal)
}

/// Peta kegagalan ke alasan data untuk UI (dipakai `LoginOutcome::reason`).
fn alasan_dari(err: FfiError) -> &'static str {
    match err {
        FfiError::Budget => "budget",
        FfiError::Network | FfiError::Io | FfiError::HttpStatus => "network",
        FfiError::UrlNotAllowed | FfiError::Internal => "internal",
    }
}

/// Alur login inti ke `url` — dipakai ekspor (URL prod) dan uji (server lokal).
async fn login_dashboard_to(url: &str, username: &str, password: &str) -> LoginOutcome {
    let gagal = |reason: &str| LoginOutcome {
        ok: false,
        reason: reason.to_string(),
        links: Vec::new(),
    };
    let mut client = match klien_login() {
        Ok(c) => c,
        Err(e) => return gagal(alasan_dari(e)),
    };
    let (outcome, body) = match rama_auth::login(&mut client, username, password, url).await {
        Ok(v) => v,
        Err(e) => return gagal(alasan_dari(e.into())),
    };
    match outcome {
        rama_auth::AuthOutcome::Accepted => match rama_account::parse_dashboard(&body, 12) {
            Some(links) => LoginOutcome {
                ok: true,
                reason: String::new(),
                links: links
                    .into_iter()
                    .map(|l| DashboardLink {
                        label: l.label,
                        href: l.href,
                    })
                    .collect(),
            },
            // 200 tetapi bukan halaman dashboard — keadaan tak terduga.
            None => gagal("internal"),
        },
        // Tantangan Basic / pengalihan: kredensial ditolak atau belum sah.
        rama_auth::AuthOutcome::ChallengeBasic | rama_auth::AuthOutcome::Redirected(_) => {
            gagal("auth")
        }
        rama_auth::AuthOutcome::Other(401) | rama_auth::AuthOutcome::Other(403) => gagal("auth"),
        rama_auth::AuthOutcome::Other(_) => gagal("network"),
    }
}

/// Login akun RAMA (HTTP Basic, D-015 tanpa formulir) lalu kembalikan
/// struktur dashboard **baca-saja** (label + href navigasi saja — tanpa
/// nilai data pribadi). Tidak ada input URL: selalu ke `DASHBOARD_URL`.
#[uniffi::export]
pub async fn login_dashboard(username: String, password: String) -> LoginOutcome {
    login_dashboard_to(DASHBOARD_URL, &username, &password).await
}

uniffi::setup_scaffolding!();

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    fn block_on<F: std::future::Future>(f: F) -> F::Output {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(f)
    }

    async fn serve(status: &'static str, body: &'static [u8]) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            if let Ok((mut sock, _)) = listener.accept().await {
                let mut buf = vec![0u8; 16384];
                let _ = sock.read(&mut buf).await;
                let head = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/pdf\r\nConnection: close\r\nContent-Length: {}\r\n\r\n",
                    body.len()
                );
                let _ = sock.write_all(head.as_bytes()).await;
                let _ = sock.write_all(body).await;
                let _ = sock.shutdown().await;
            }
        });
        format!("http://{addr}")
    }

    #[test]
    fn unduh_lokal_berhasil() {
        block_on(async {
            let isi: &[u8] = b"%PDF-1.4 uji F5";
            let base = serve("200 OK", isi).await;
            let tmp = tempfile::tempdir().unwrap();
            let dest = tmp.path().join("contoh.pdf");
            let hasil = download_document(
                format!("{base}/id/eprint/1/1/contoh.pdf"),
                dest.to_string_lossy().into_owned(),
            )
            .await
            .unwrap();
            assert_eq!(hasil.bytes, isi.len() as u64);
            assert_eq!(hasil.content_type.as_deref(), Some("application/pdf"));
            assert_eq!(std::fs::read(&dest).unwrap(), isi);
        });
    }

    #[test]
    fn host_luar_ditolak_tanpa_jaringan() {
        block_on(async {
            let err = download_document(
                "https://contoh.test/x.pdf".to_string(),
                "/tmp/x.pdf".to_string(),
            )
            .await
            .unwrap_err();
            assert!(matches!(err, FfiError::UrlNotAllowed));
            let skema = download_document(
                "ftp://rama.unimal.ac.id/x.pdf".to_string(),
                "/tmp/x.pdf".to_string(),
            )
            .await
            .unwrap_err();
            assert!(matches!(skema, FfiError::UrlNotAllowed));
        });
    }

    #[test]
    fn status_gagal_jadi_galat_bertipe() {
        block_on(async {
            let base = serve("404 Not Found", b"").await;
            let tmp = tempfile::tempdir().unwrap();
            let err = download_document(
                format!("{base}/hilang.pdf"),
                tmp.path().join("hilang.pdf").to_string_lossy().into_owned(),
            )
            .await
            .unwrap_err();
            assert!(matches!(err, FfiError::HttpStatus));
        });
    }

    const DASHBOARD_HTML: &str = r#"<!DOCTYPE html>
<html><head><title>User Home</title></head><body>
<a href="/cgi/users/home?screen=Items">User Workarea</a>
<a href="https://rama.unimal.ac.id/cgi/users/home?screen=User%3A%3AView">Profile</a>
<a href="/cgi/logout">Logout</a>
</body></html>"#;

    #[test]
    fn login_sukses_dapat_struktur_dashboard() {
        block_on(async {
            let base = serve("200 OK", DASHBOARD_HTML.as_bytes()).await;
            let url = format!("{base}/cgi/users/home");
            let hasil = login_dashboard_to(&url, "u", "p").await;
            assert!(hasil.ok);
            assert!(hasil.reason.is_empty());
            assert!(hasil.links.iter().any(|l| l.label == "Profile"));
            assert!(hasil.links.iter().any(|l| l.label == "Logout"));
        });
    }

    #[test]
    fn login_ditolak_401_jadi_auth() {
        block_on(async {
            let base = serve("401 Unauthorized", b"").await;
            let url = format!("{base}/cgi/users/home");
            let hasil = login_dashboard_to(&url, "u", "p").await;
            assert!(!hasil.ok);
            assert_eq!(hasil.reason, "auth");
            assert!(hasil.links.is_empty());
        });
    }

    #[test]
    fn login_200_bukan_dashboard_jadi_internal() {
        block_on(async {
            let isi = b"<html><body><a href=\"/view/year/\">By Years</a></body></html>";
            let base = serve("200 OK", isi).await;
            let url = format!("{base}/cgi/users/home");
            let hasil = login_dashboard_to(&url, "u", "p").await;
            assert!(!hasil.ok);
            assert_eq!(hasil.reason, "internal");
        });
    }
}
