//! Autentikasi RAMA — alur tantangan HTTP Basic.
//!
//! Dasar [HASIL-INSPEKSI] `docs/rea/rama/07-login-public.md` /
//! `08-login.md` dan keputusan D-015: server **tidak memiliki form login**;
//! `/cgi/users/*` dijaga tantangan HTTP Basic. Karena itu krate ini hanya
//! menilai tantangan/hasil — tidak ada POST formulir.

use rama_http::RamaClient;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error(transparent)]
    Http(#[from] rama_http::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

/// Hasil pemeriksaan terhadap URL terlindungi.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AuthOutcome {
    /// 2xx — kredensial diterima (atau halaman memang terbuka).
    Accepted,
    /// 401 + tantangan `Basic` — kredensial ditolak atau belum dipasang.
    ChallengeBasic,
    /// Pengalihan ke lokasi lain.
    Redirected(String),
    /// Status lain (mis. 500).
    Other(u16),
}

/// Apakah `WWW-Authenticate` menyebut tantangan Basic (pencocokan besar-kecil-abaikan)?
pub fn is_basic_challenge(header: Option<&str>) -> bool {
    header.is_some_and(|h| {
        h.trim()
            .get(..5)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("basic"))
    })
}

/// Periksa status autentikasi: GET tanpa mengikuti pengalihan ke `protected_url`.
pub async fn verify(client: &RamaClient, protected_url: &str) -> Result<AuthOutcome> {
    let fetched = client.get_no_redirect(protected_url).await?;
    Ok(match fetched.status {
        200..=299 => AuthOutcome::Accepted,
        300..=399 => AuthOutcome::Redirected(fetched.location.unwrap_or_default()),
        401 if is_basic_challenge(fetched.www_authenticate.as_deref()) => {
            AuthOutcome::ChallengeBasic
        }
        other => AuthOutcome::Other(other),
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use rama_http::ClientConfig;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    fn block_on<F: std::future::Future>(f: F) -> F::Output {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(f)
    }

    fn fast_client() -> RamaClient {
        let mut cfg =
            ClientConfig::new("RamaUnimalMobile/0.1.0 (https://example.test; klien tidak resmi)");
        cfg.min_interval = std::time::Duration::from_millis(5);
        RamaClient::new(rama_http::MethodPolicy::ReadOnly, cfg).unwrap()
    }

    /// Server uji: 401+Basic tanpa Authorization; 200 bila Authorization ada.
    async fn serve_auth() -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            loop {
                let Ok((mut sock, _)) = listener.accept().await else {
                    break;
                };
                let mut buf = vec![0u8; 16384];
                let n = sock.read(&mut buf).await.unwrap_or(0);
                let request = String::from_utf8_lossy(&buf[..n]).to_ascii_lowercase();
                let response = if request.contains("authorization: basic ") {
                    "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: 2\r\n\r\nok"
                } else {
                    "HTTP/1.1 401 Unauthorized\r\nWWW-Authenticate: Basic realm=\"RAMA\"\r\nConnection: close\r\nContent-Length: 0\r\n\r\n"
                };
                let _ = sock.write_all(response.as_bytes()).await;
                let _ = sock.shutdown().await;
            }
        });
        format!("http://{addr}")
    }

    /// Server uji dengan respons tetap.
    async fn serve_tetap(respons: &'static str) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            loop {
                let Ok((mut sock, _)) = listener.accept().await else {
                    break;
                };
                let mut buf = vec![0u8; 16384];
                let _ = sock.read(&mut buf).await;
                let _ = sock.write_all(respons.as_bytes()).await;
                let _ = sock.shutdown().await;
            }
        });
        format!("http://{addr}")
    }

    #[test]
    fn deteksi_tantangan_basic() {
        assert!(is_basic_challenge(Some("Basic realm=\"RAMA\"")));
        assert!(is_basic_challenge(Some("basic")));
        assert!(is_basic_challenge(Some("  BASIC realm=x  ")));
        assert!(!is_basic_challenge(Some("Digest realm=x")));
        assert!(!is_basic_challenge(Some("")));
        assert!(!is_basic_challenge(None));
    }

    #[test]
    fn verify_tantangan_lalu_diterima() {
        block_on(async {
            let base = serve_auth().await;
            let url = format!("{base}/cgi/users/home");

            let tanpa_kredensial = verify(&fast_client(), &url).await.unwrap();
            assert_eq!(tanpa_kredensial, AuthOutcome::ChallengeBasic);

            let mut dengan = fast_client();
            dengan.set_basic_auth("uji-user".to_string(), "uji-pass".to_string());
            let hasil = verify(&dengan, &url).await.unwrap();
            assert_eq!(hasil, AuthOutcome::Accepted);
        });
    }

    #[test]
    fn verify_status_lain() {
        block_on(async {
            let basis = serve_tetap(
                "HTTP/1.1 302 Found\r\nLocation: /login\r\nConnection: close\r\nContent-Length: 0\r\n\r\n",
            )
            .await;
            let hasil = verify(&fast_client(), &format!("{basis}/x")).await.unwrap();
            assert_eq!(hasil, AuthOutcome::Redirected("/login".to_string()));

            let basis_500 = serve_tetap(
                "HTTP/1.1 500 Internal Server Error\r\nConnection: close\r\nContent-Length: 0\r\n\r\n",
            )
            .await;
            let lain = verify(&fast_client(), &format!("{basis_500}/x"))
                .await
                .unwrap();
            assert_eq!(lain, AuthOutcome::Other(500));
        });
    }
}
