//! Pengunduhan berkas **atas tindakan pengguna** — melalui klien sopan
//! (User-Agent, laju, anggaran, backoff sudah dipegang `rama-http`).
//!
//! Hanya GET; tidak ada pemanenan massal (aturan jaringan F3). Badan biner
//! dibaca apa adanya (tanpa decode teks) dan ditulis atomik ke tujuan.

use std::path::{Path, PathBuf};

use rama_http::RamaClient;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error(transparent)]
    Http(#[from] rama_http::Error),

    #[error("IO: {0}")]
    Io(#[from] std::io::Error),

    #[error("server membalas HTTP {0} — berkas tidak diunduh")]
    HttpStatus(u16),
}

pub type Result<T> = std::result::Result<T, Error>;

/// Hasil unduhan yang berhasil.
#[derive(Debug, Clone)]
pub struct Downloaded {
    pub path: PathBuf,
    pub bytes: u64,
    pub content_type: Option<String>,
}

/// Unduh `url` ke `dest` (induk direktori dibuat bila perlu; tulis atomik).
/// Hanya status 2xx diterima — status lain tidak menyentuh `dest`.
pub async fn download(client: &RamaClient, url: &str, dest: &Path) -> Result<Downloaded> {
    let fetched = client.get_bytes(url).await?;
    if !fetched.ok_status() {
        return Err(Error::HttpStatus(fetched.status));
    }
    if let Some(parent) = dest.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let mut tmp_name = dest.as_os_str().to_os_string();
    tmp_name.push(".part");
    let tmp = PathBuf::from(tmp_name);
    std::fs::write(&tmp, &fetched.body)?;
    std::fs::rename(&tmp, dest)?;
    Ok(Downloaded {
        path: dest.to_path_buf(),
        bytes: fetched.body.len() as u64,
        content_type: fetched.content_type,
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use rama_http::{ClientConfig, MethodPolicy};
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
        RamaClient::new(MethodPolicy::ReadOnly, cfg).unwrap()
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
    fn unduh_berhasil_ke_dest() {
        block_on(async {
            let isi: &[u8] = b"%PDF-1.4\x00\xFF isi uji";
            let base = serve("200 OK", isi).await;
            let tmp = tempfile::tempdir().unwrap();
            let dest = tmp.path().join("pdf/uji.pdf");

            let hasil = download(&fast_client(), &format!("{base}/x.pdf"), &dest)
                .await
                .unwrap();
            assert_eq!(hasil.path, dest);
            assert_eq!(hasil.bytes, isi.len() as u64);
            assert_eq!(hasil.content_type.as_deref(), Some("application/pdf"));
            assert_eq!(std::fs::read(&dest).unwrap(), isi);
            // tidak ada sisa .part
            assert!(!dest.with_extension("pdf.part").exists());
        });
    }

    #[test]
    fn status_gagal_tidak_menyentuh_dest() {
        block_on(async {
            let base = serve("404 Not Found", b"").await;
            let tmp = tempfile::tempdir().unwrap();
            let dest = tmp.path().join("hilang.pdf");
            let err = download(&fast_client(), &format!("{base}/x.pdf"), &dest)
                .await
                .unwrap_err();
            assert!(matches!(err, Error::HttpStatus(404)));
            assert!(!dest.exists());
        });
    }
}
