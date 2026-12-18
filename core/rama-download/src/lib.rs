//! Pengunduhan berkas **atas tindakan pengguna** — melalui klien sopan
//! (User-Agent, laju, anggaran, backoff sudah dipegang `rama-http`).
//!
//! Hanya GET; tidak ada pemanenan massal (aturan jaringan F3). Badan biner
//! ditulis bertahap ke `.part` lalu direname atomik — potongan yang sudah
//! diterima bertahan saat koneksi putus dan dilanjutkan dengan
//! `Range: bytes={N}-` pada percobaan berikutnya (§13 sambung-ulang).

use std::collections::HashMap;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, Weak};

use tokio::sync::Mutex as AsyncMutex;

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

/// Mutex per tujuan mencegah dua unduhan dalam proses yang sama menulis
/// file sementara yang sama. Weak + pembersihan membatasi pertumbuhan registry.
static DESTINATION_LOCKS: OnceLock<Mutex<HashMap<PathBuf, Weak<AsyncMutex<()>>>>> = OnceLock::new();

fn lock_for_destination(dest: &Path) -> Arc<AsyncMutex<()>> {
    let parent = dest
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let parent = parent
        .canonicalize()
        .unwrap_or_else(|_| parent.to_path_buf());
    let key = parent.join(dest.file_name().unwrap_or_default());
    let registry = DESTINATION_LOCKS.get_or_init(|| Mutex::new(HashMap::new()));
    let mut locks = registry
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    locks.retain(|_, lock| lock.strong_count() > 0);
    if let Some(lock) = locks.get(&key).and_then(Weak::upgrade) {
        return lock;
    }
    let lock = Arc::new(AsyncMutex::new(()));
    locks.insert(key, Arc::downgrade(&lock));
    lock
}

/// Unduh `url` ke `dest` (induk direktori dibuat bila perlu).
///
/// - `dest` sudah ada → langsung sukses, tanpa permintaan jaringan.
/// - Potongan `.part` yang tersisa dilanjutkan dengan `Range`; server yang
///   mengabaikan Range (balas 200 penuh) atau menjawab 416 memicu satu
///   kali unduh ulang dari nol — hasil selalu berkas penuh yang benar.
/// - Hanya status 2xx diterima; status lain tidak menyentuh `dest`
///   (`.part` berisi potongan tetap dipertahankan untuk sambung-ulang).
pub async fn download(client: &RamaClient, url: &str, dest: &Path) -> Result<Downloaded> {
    if let Some(parent) = dest.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let destination_lock = lock_for_destination(dest);
    let _guard = destination_lock.lock().await;

    if let Ok(meta) = std::fs::metadata(dest) {
        if meta.is_file() {
            return Ok(Downloaded {
                path: dest.to_path_buf(),
                bytes: meta.len(),
                content_type: None,
            });
        }
    }
    let mut tmp_name = dest.as_os_str().to_os_string();
    tmp_name.push(".part");
    let tmp = PathBuf::from(tmp_name);

    let mut offset = std::fs::metadata(&tmp).map(|m| m.len()).unwrap_or(0);
    let content_type = loop {
        let mut file = OpenOptions::new()
            .create(true)
            .write(true)
            .append(offset > 0)
            .truncate(offset == 0)
            .open(&tmp)?;
        let mut tulis = |potongan: &[u8]| -> std::io::Result<()> {
            file.write_all(potongan)?;
            file.flush()
        };
        let hasil = client.get_bytes_to(url, offset, &mut tulis).await;
        drop(tulis);
        drop(file);
        let (status, ct) = match hasil {
            Ok(response) => response,
            Err(error @ rama_http::Error::InvalidRangeResponse(_)) => {
                // Respons 206 yang tidak konsisten tidak boleh meninggalkan
                // byte yang belum tervalidasi di depan offset lama.
                OpenOptions::new().write(true).open(&tmp)?.set_len(offset)?;
                return Err(Error::Http(error));
            }
            Err(error) => return Err(Error::Http(error)),
        };
        match status {
            200 if offset > 0 => {
                // Server mengabaikan `Range`: `.part` kini [lama][penuh] —
                // buang, lalu unduh ulang sekali dari nol (bukan corrupt).
                std::fs::remove_file(&tmp)?;
                offset = 0;
                continue;
            }
            200 if offset == 0 => break ct,
            206 if offset > 0 => break ct,
            416 if offset > 0 => {
                // Offset melebihi ukuran berkas — mulai ulang dari nol.
                std::fs::remove_file(&tmp)?;
                offset = 0;
                continue;
            }
            lain => {
                // Buang `.part` yang masih kosong agar tak jadi sampah;
                // potongan nyata dipertahankan untuk percobaan berikutnya.
                if std::fs::metadata(&tmp)
                    .map(|m| m.len() == 0)
                    .unwrap_or(false)
                {
                    let _ = std::fs::remove_file(&tmp);
                }
                return Err(Error::HttpStatus(lain));
            }
        }
    };
    std::fs::rename(&tmp, dest)?;
    Ok(Downloaded {
        path: dest.to_path_buf(),
        bytes: std::fs::metadata(dest)?.len(),
        content_type,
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

    /// Server uji dengan urutan respons (satu per koneksi) dan perekam
    /// teks permintaan — dipakai uji sambung-ulang `Range`.
    async fn serve_urut(
        responses: Vec<String>,
    ) -> (String, tokio::sync::mpsc::UnboundedReceiver<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        tokio::spawn(async move {
            for respons in responses {
                let Ok((mut sock, _)) = listener.accept().await else {
                    break;
                };
                let mut buf = vec![0u8; 16384];
                let n = sock.read(&mut buf).await.unwrap_or(0);
                let _ = tx.send(String::from_utf8_lossy(&buf[..n]).to_string());
                let _ = sock.write_all(respons.as_bytes()).await;
                let _ = sock.shutdown().await;
            }
        });
        (format!("http://{addr}"), rx)
    }

    fn respons(status: &str, extra: &[(&str, &str)], body: &[u8]) -> String {
        let mut out =
            format!("HTTP/1.1 {status}\r\nContent-Type: application/pdf\r\nConnection: close\r\n");
        for (name, value) in extra {
            out.push_str(&format!("{name}: {value}\r\n"));
        }
        out.push_str(&format!("Content-Length: {}\r\n\r\n", body.len()));
        out.push_str(&String::from_utf8_lossy(body));
        out
    }

    fn part_path(dest: &Path) -> PathBuf {
        let mut name = dest.as_os_str().to_os_string();
        name.push(".part");
        PathBuf::from(name)
    }

    #[test]
    fn unduhan_serentak_ke_tujuan_sama_hanya_mengirim_satu_permintaan() {
        block_on(async {
            let isi = b"%PDF-1.4 isi tunggal";
            let (base, mut rx) = serve_urut(vec![respons("200 OK", &[], isi)]).await;
            let tmp = tempfile::tempdir().unwrap();
            let dest = tmp.path().join("serentak.pdf");
            let client = Arc::new(fast_client());
            let url = format!("{base}/x.pdf");

            let client_pertama = Arc::clone(&client);
            let url_pertama = url.clone();
            let dest_pertama = dest.clone();
            let pertama = tokio::spawn(async move {
                download(&client_pertama, &url_pertama, &dest_pertama).await
            });

            let client_kedua = Arc::clone(&client);
            let url_kedua = url.clone();
            let dest_kedua = dest.clone();
            let kedua = tokio::spawn(async move {
                download(&client_kedua, &url_kedua, &dest_kedua).await
            });

            let pertama = pertama.await.unwrap().unwrap();
            let kedua = kedua.await.unwrap().unwrap();

            assert_eq!(pertama.bytes, isi.len() as u64);
            assert_eq!(kedua.bytes, isi.len() as u64);
            assert_eq!(std::fs::read(&dest).unwrap(), isi);
            let _ = rx.recv().await.unwrap();
            assert!(
                rx.try_recv().is_err(),
                "hanya satu GET boleh memakai file sementara"
            );
        });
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
            // .part kosong tidak tertinggal sebagai sampah
            assert!(!part_path(&dest).exists());
        });
    }

    #[test]
    fn sambung_ulang_dari_part_dengan_range() {
        block_on(async {
            // Potongan lama "AAA" (3 byte) → kirim Range: bytes=3- →206 "BBB".
            let (base, mut rx) = serve_urut(vec![respons(
                "206 Partial Content",
                &[("Content-Range", "bytes 3-5/6")],
                b"BBB",
            )])
            .await;
            let tmp = tempfile::tempdir().unwrap();
            let dest = tmp.path().join("lanjut.pdf");
            std::fs::write(part_path(&dest), b"AAA").unwrap();

            let hasil = download(&fast_client(), &format!("{base}/x.pdf"), &dest)
                .await
                .unwrap();
            assert_eq!(std::fs::read(&dest).unwrap(), b"AAABBB");
            assert_eq!(hasil.bytes, 6);
            assert_eq!(hasil.content_type.as_deref(), Some("application/pdf"));
            assert!(!part_path(&dest).exists());

            let request = rx.recv().await.unwrap().to_ascii_lowercase();
            assert!(
                request.contains("range: bytes=3-"),
                "header Range wajib menyambung dari offset .part: {request}"
            );
        });
    }

    #[test]
    fn content_range_yang_tidak_sesuai_ditolak_tanpa_mengubah_part() {
        block_on(async {
            let (base, _rx) = serve_urut(vec![respons(
                "206 Partial Content",
                &[("Content-Range", "bytes 2-5/6")],
                b"BBBB",
            )])
            .await;
            let tmp = tempfile::tempdir().unwrap();
            let dest = tmp.path().join("range-salah.pdf");
            let part = part_path(&dest);
            std::fs::write(&part, b"AAA").unwrap();

            let err = download(&fast_client(), &format!("{base}/x.pdf"), &dest)
                .await
                .unwrap_err();
            assert!(matches!(
                err,
                Error::Http(rama_http::Error::InvalidRangeResponse(_))
            ));
            assert_eq!(std::fs::read(&part).unwrap(), b"AAA");
            assert!(!dest.exists());
        });
    }

    #[test]
    fn rentang_tidak_lengkap_ditolak_dan_part_dipulihkan() {
        block_on(async {
            let (base, _rx) = serve_urut(vec![respons(
                "206 Partial Content",
                &[("Content-Range", "bytes 3-4/6")],
                b"BB",
            )])
            .await;
            let tmp = tempfile::tempdir().unwrap();
            let dest = tmp.path().join("range-tidak-lengkap.pdf");
            let part = part_path(&dest);
            std::fs::write(&part, b"AAA").unwrap();

            let err = download(&fast_client(), &format!("{base}/x.pdf"), &dest)
                .await
                .unwrap_err();
            assert!(matches!(
                err,
                Error::Http(rama_http::Error::InvalidRangeResponse(_))
            ));
            assert_eq!(std::fs::read(&part).unwrap(), b"AAA");
            assert!(!dest.exists());
        });
    }

    #[test]
    fn server_abaikan_range_mengunduh_ulang_penuh() {
        block_on(async {
            // Server membalas 200 penuh walau diminta Range → ulang dari nol.
            let (base, mut rx) = serve_urut(vec![
                respons("200 OK", &[], b"PENUH"),
                respons("200 OK", &[], b"PENUH"),
            ])
            .await;
            let tmp = tempfile::tempdir().unwrap();
            let dest = tmp.path().join("ulang.pdf");
            std::fs::write(part_path(&dest), b"LAMA").unwrap();

            let hasil = download(&fast_client(), &format!("{base}/x.pdf"), &dest)
                .await
                .unwrap();
            // Bukan "LMAPENUH" — berkas akhir harus penuh yang benar.
            assert_eq!(std::fs::read(&dest).unwrap(), b"PENUH");
            assert_eq!(hasil.bytes, 5);
            let _ = rx.recv().await.unwrap();
            let _ = rx.recv().await.unwrap();
        });
    }

    #[test]
    fn range_416_memulai_dari_nol() {
        block_on(async {
            let (base, mut rx) = serve_urut(vec![
                respons("416 Range Not Satisfiable", &[], b""),
                respons("200 OK", &[], b"BENAR"),
            ])
            .await;
            let tmp = tempfile::tempdir().unwrap();
            let dest = tmp.path().join("416.pdf");
            std::fs::write(part_path(&dest), b"OFFSET-TERLALU-PANJANG").unwrap();

            let hasil = download(&fast_client(), &format!("{base}/x.pdf"), &dest)
                .await
                .unwrap();
            assert_eq!(std::fs::read(&dest).unwrap(), b"BENAR");
            assert_eq!(hasil.bytes, 5);
            let _ = rx.recv().await.unwrap();
            let _ = rx.recv().await.unwrap();
        });
    }

    #[test]
    fn dest_ada_tanpa_permintaan_jaringan() {
        block_on(async {
            let tmp = tempfile::tempdir().unwrap();
            let dest = tmp.path().join("sudah.pdf");
            std::fs::write(&dest, b"%PDF-1.4 sudah terunduh").unwrap();
            // URL yang mustahil dihubungi — bila jaringan tersentuh, test gagal.
            let hasil = download(&fast_client(), "http://127.0.0.1:1/x.pdf", &dest)
                .await
                .unwrap();
            assert_eq!(hasil.bytes, std::fs::metadata(&dest).unwrap().len());
            assert_eq!(hasil.content_type, None);
        });
    }
}
