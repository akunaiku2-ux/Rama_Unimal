//! Uji integrasi klien HTTP terhadap server uji lokal dalam proses
//! (tanpa jaringan eksternal): User-Agent, cache bersyarat, probe
//! pengalihan, backoff 429, anggaran, dan lampiran Basic.

#![allow(clippy::unwrap_used)]

use std::time::{Duration, Instant};

use rama_http::{ClientConfig, MethodPolicy, RamaClient};
use reqwest::Method;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// Jalankan future pada runtime current-thread (tanpa makro tokio).
fn block_on<F: std::future::Future>(f: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(f)
}

/// Server uji minimal: satu respons tulus per koneksi, merekam setiap
/// permintaan yang diterima melalui kanal.
async fn serve(responses: Vec<String>) -> (String, tokio::sync::mpsc::UnboundedReceiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    tokio::spawn(async move {
        for response in responses {
            let Ok((mut sock, _)) = listener.accept().await else {
                break;
            };
            let mut buf = vec![0u8; 16384];
            let n = sock.read(&mut buf).await.unwrap_or(0);
            let _ = tx.send(String::from_utf8_lossy(&buf[..n]).to_string());
            let _ = sock.write_all(response.as_bytes()).await;
            let _ = sock.shutdown().await;
        }
    });
    (format!("http://{addr}"), rx)
}

fn response(status: &str, headers: &[(&str, &str)], body: &str) -> String {
    let mut out = format!("HTTP/1.1 {status}\r\nConnection: close\r\n");
    for (name, value) in headers {
        out.push_str(&format!("{name}: {value}\r\n"));
    }
    out.push_str(&format!("Content-Length: {}\r\n\r\n", body.len()));
    out.push_str(body);
    out
}

fn fast_config() -> ClientConfig {
    let mut cfg =
        ClientConfig::new("RamaUnimalMobile/0.1.0 (https://example.test; klien tidak resmi)");
    cfg.min_interval = Duration::from_millis(5);
    cfg
}

#[test]
fn get_mengirim_user_agent_dan_mengembalikan_badan() {
    block_on(async {
        let (base, mut rx) = serve(vec![response(
            "200 OK",
            &[("Content-Type", "text/html; charset=utf-8")],
            "<html><title>OK</title></html>",
        )])
        .await;
        let client = RamaClient::new(MethodPolicy::ReadOnly, fast_config()).unwrap();
        let fetched = client.get(&format!("{base}/view/year/")).await.unwrap();
        assert_eq!(fetched.status, 200);
        assert!(fetched.is_html());
        assert!(fetched.ok_status());
        assert!(fetched.body.contains("<title>OK</title>"));
        let request = rx.recv().await.unwrap();
        assert!(request.starts_with("GET /view/year/ HTTP/1.1"));
        assert!(
            request
                .to_ascii_lowercase()
                .contains("user-agent: ramaunimalmobile/0.1.0"),
            "User-Agent aplikasi wajib terkirim: {request}"
        );
    });
}

#[test]
fn cache_bersyarat_memakai_etag_lalu_304() {
    block_on(async {
        let (base, mut rx) = serve(vec![
            response(
                "200 OK",
                &[
                    ("Content-Type", "text/html"),
                    ("ETag", "W/\"v1\""),
                    ("Last-Modified", "Mon, 01 Jan 2026 00:00:00 GMT"),
                ],
                "<html>v1</html>",
            ),
            response("304 Not Modified", &[], ""),
        ])
        .await;
        let client = RamaClient::new(MethodPolicy::ReadOnly, fast_config()).unwrap();
        let url = format!("{base}/id/eprint/1");
        let pertama = client.get(&url).await.unwrap();
        assert_eq!(pertama.status, 200);
        assert!(!pertama.not_modified);

        let kedua = client.get(&url).await.unwrap();
        assert_eq!(kedua.status, 304);
        assert!(kedua.not_modified);
        assert!(kedua.body.is_empty());

        rx.recv().await.unwrap();
        let request_kedua = rx.recv().await.unwrap();
        assert!(
            request_kedua
                .to_ascii_lowercase()
                .contains("if-none-match: w/\"v1\""),
            "validator ETag wajib dikirim pada permintaan kedua: {request_kedua}"
        );
        assert!(
            request_kedua
                .to_ascii_lowercase()
                .contains("if-modified-since: mon, 01 jan 2026 00:00:00 gmt"),
            "validator Last-Modified wajib dikirim: {request_kedua}"
        );
    });
}

#[test]
fn probe_tidak_mengikuti_pengalihan_tetapi_get_mengikuti() {
    block_on(async {
        let (base, _rx) = serve(vec![
            response("302 Found", &[("Location", "/cgi/users/login")], ""),
            response("302 Found", &[("Location", "/cgi/users/login")], ""),
            response(
                "200 OK",
                &[("Content-Type", "text/html")],
                "<html>ikut</html>",
            ),
        ])
        .await;
        let client = RamaClient::new(MethodPolicy::ReadOnly, fast_config()).unwrap();

        let probe = client
            .get_no_redirect(&format!("{base}/cgi/users/home"))
            .await
            .unwrap();
        assert_eq!(probe.status, 302);
        assert_eq!(probe.location.as_deref(), Some("/cgi/users/login"));

        let ikut = client.get(&format!("{base}/cgi/users/home")).await.unwrap();
        assert_eq!(ikut.status, 200);
        assert!(ikut.url.ends_with("/cgi/users/login"));
        assert!(ikut.body.contains("ikut"));
    });
}

#[test]
fn respons_206_tanpa_range_diminta_ditolak() {
    block_on(async {
        let (base, _rx) = serve(vec![response(
            "206 Partial Content",
            &[("Content-Range", "bytes 0-2/3")],
            "abc",
        )])
        .await;
        let client = RamaClient::new(MethodPolicy::ReadOnly, fast_config()).unwrap();
        let mut body = Vec::new();
        let error = client
            .get_bytes_to(&format!("{base}/f.pdf"), 0, &mut |part| {
                body.extend_from_slice(part);
                Ok(())
            })
            .await
            .unwrap_err();
        assert!(matches!(error, rama_http::Error::InvalidRangeResponse(_)));
        assert!(body.is_empty());
    });
}

#[test]
fn post_login_tidak_mengikuti_redirect_307_ke_path_lain() {
    block_on(async {
        let (base, mut rx) = serve(vec![response(
            "307 Temporary Redirect",
            &[("Location", "/cgi/users/home")],
            "",
        )])
        .await;
        let client = RamaClient::new(MethodPolicy::LoginOnly, fast_config()).unwrap();
        let fetched = client
            .send(
                Method::POST,
                &format!("{base}/cgi/users/login"),
                true,
                false,
            )
            .await
            .unwrap();
        assert_eq!(fetched.status, 307);
        let request = rx.recv().await.unwrap();
        assert!(request.starts_with("POST /cgi/users/login HTTP/1.1"));
    });
}

#[test]
fn backoff_429_menghormati_retry_after_lalu_berhasil() {
    block_on(async {
        let (base, mut rx) = serve(vec![
            response("429 Too Many Requests", &[("Retry-After", "0")], ""),
            response(
                "200 OK",
                &[("Content-Type", "text/plain")],
                "setelah backoff",
            ),
        ])
        .await;
        let client = RamaClient::new(MethodPolicy::ReadOnly, fast_config()).unwrap();
        let fetched = client.get(&format!("{base}/limited")).await.unwrap();
        assert_eq!(fetched.status, 200);
        assert_eq!(fetched.body, "setelah backoff");
        let pertama = rx.recv().await.unwrap();
        let kedua = rx.recv().await.unwrap();
        assert!(pertama.starts_with("GET /limited"));
        assert!(kedua.starts_with("GET /limited"));
        assert_eq!(
            client.used(),
            2,
            "retry dihitung sebagai percobaan jaringan"
        );
    });
}

#[test]
fn anggaran_menghitung_retry_sebagai_percobaan_jaringan() {
    block_on(async {
        let (base, mut rx) = serve(vec![response(
            "429 Too Many Requests",
            &[("Retry-After", "0")],
            "",
        )])
        .await;
        let mut cfg = fast_config();
        cfg.budget = 1;
        let client = RamaClient::new(MethodPolicy::ReadOnly, cfg).unwrap();
        let err = client.get(&format!("{base}/limited")).await.unwrap_err();
        assert!(matches!(err, rama_http::Error::BudgetExceeded(1)));
        assert_eq!(client.used(), 1);
        let request = rx.recv().await.unwrap();
        assert!(request.starts_with("GET /limited"));
    });
}

#[test]
fn anggaran_menghentikan_permintaan_berlebih() {
    block_on(async {
        let (base, _rx) = serve(vec![response("200 OK", &[], "satu")]).await;
        let mut cfg = fast_config();
        cfg.budget = 1;
        let client = RamaClient::new(MethodPolicy::ReadOnly, cfg).unwrap();
        let pertama = client.get(&format!("{base}/a")).await.unwrap();
        assert_eq!(pertama.status, 200);
        let err = client.get(&format!("{base}/b")).await.unwrap_err();
        assert!(matches!(err, rama_http::Error::BudgetExceeded(1)));
        assert_eq!(client.used(), 1);
    });
}

#[test]
fn metode_terlarang_ditolak_tanpa_jaringan() {
    block_on(async {
        let client = RamaClient::new(MethodPolicy::ReadOnly, fast_config()).unwrap();
        let err = client
            .send(Method::DELETE, "http://127.0.0.1:9/id/eprint/1", true, true)
            .await
            .unwrap_err();
        assert!(matches!(err, rama_http::Error::MethodNotAllowed(_)));
        assert_eq!(client.used(), 0, "penolakan metode tak memakan anggaran");
    });
}

#[test]
fn basic_auth_terlampir_pada_permintaan() {
    block_on(async {
        let (base, mut rx) = serve(vec![response("200 OK", &[], "terautentikasi")]).await;
        let mut client = RamaClient::new(MethodPolicy::ReadOnly, fast_config()).unwrap();
        client.set_basic_auth("uji-user".to_string(), "uji-pass".to_string());
        let fetched = client.get(&format!("{base}/cgi/users/home")).await.unwrap();
        assert_eq!(fetched.status, 200);
        let request = rx.recv().await.unwrap();
        assert!(
            request
                .to_ascii_lowercase()
                .contains("authorization: basic "),
            "header Authorization wajib ada: {request}"
        );
    });
}

#[test]
fn get_bytes_mengembalikan_byte_asli_tanpa_decode() {
    block_on(async {
        // Badan biner non-UTF8: byte harus utuh, tidak melalui String.
        let biner: &[u8] = &[
            0x25, 0x50, 0x44, 0x46, 0x2D, 0x31, 0x2E, 0x34, 0x00, 0xFF, 0xFE,
        ];
        let mut header =
            "HTTP/1.1 200 OK\r\nContent-Type: application/pdf\r\nConnection: close\r\n".to_string();
        header.push_str(&format!("Content-Length: {}\r\n\r\n", biner.len()));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            if let Ok((mut sock, _)) = listener.accept().await {
                let mut buf = vec![0u8; 16384];
                let _ = sock.read(&mut buf).await;
                let _ = sock.write_all(header.as_bytes()).await;
                let _ = sock.write_all(biner).await;
                let _ = sock.shutdown().await;
            }
        });
        let client = RamaClient::new(MethodPolicy::ReadOnly, fast_config()).unwrap();
        let fetched = client
            .get_bytes(&format!("http://{addr}/id/eprint/1.pdf"))
            .await
            .unwrap();
        assert_eq!(fetched.status, 200);
        assert_eq!(fetched.body, biner);
        assert_eq!(fetched.content_type.as_deref(), Some("application/pdf"));
        assert!(fetched.ok_status());
    });
}

#[test]
fn laju_minimum_antar_permintaan_diterapkan() {
    block_on(async {
        let (base, _rx) = serve(vec![
            response("200 OK", &[], "a"),
            response("200 OK", &[], "b"),
        ])
        .await;
        let mut cfg = fast_config();
        cfg.min_interval = Duration::from_millis(80);
        let client = RamaClient::new(MethodPolicy::ReadOnly, cfg).unwrap();
        let mulai = Instant::now();
        client.get(&format!("{base}/1")).await.unwrap();
        client.get(&format!("{base}/2")).await.unwrap();
        let berlalu = mulai.elapsed();
        assert!(
            berlalu >= Duration::from_millis(80),
            "jarak minimum 80 ms wajib terasa, terukur {berlalu:?}"
        );
    });
}

#[test]
fn kegagalan_sambungan_diulang_otomatis_lalu_berhasil() {
    block_on(async {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            // Percobaan pertama: terima lalu tutup tanpa respons —
            // hyper melaporkan galat transport (koneksi terputus).
            if let Ok((sock, _)) = listener.accept().await {
                drop(sock);
            }
            // Percobaan kedua: respons tulus.
            if let Ok((mut sock, _)) = listener.accept().await {
                let mut buf = vec![0u8; 16384];
                let _ = sock.read(&mut buf).await;
                let _ = sock
                    .write_all(response("200 OK", &[], "ok").as_bytes())
                    .await;
                let _ = sock.shutdown().await;
            }
        });
        let client = RamaClient::new(MethodPolicy::ReadOnly, fast_config()).unwrap();
        let fetched = client
            .get(&format!("http://{addr}/uji-putus"))
            .await
            .unwrap();
        assert_eq!(
            fetched.status, 200,
            "retry transport harus menutup putus sementara"
        );
        assert_eq!(fetched.body, "ok");
    });
}

#[test]
fn get_bytes_range_mengirim_header_dan_streaming() {
    block_on(async {
        let (base, mut rx) = serve(vec![response(
            "206 Partial Content",
            &[
                ("Content-Type", "application/pdf"),
                ("Content-Range", "bytes 3-5/6"),
            ],
            "BBB",
        )])
        .await;
        let client = RamaClient::new(MethodPolicy::ReadOnly, fast_config()).unwrap();
        let mut kumpul: Vec<u8> = Vec::new();
        let (status, content_type) = client
            .get_bytes_to(
                &format!("{base}/id/eprint/1.pdf"),
                3,
                &mut |p: &[u8]| -> std::io::Result<()> {
                    kumpul.extend_from_slice(p);
                    Ok(())
                },
            )
            .await
            .unwrap();
        assert_eq!(status, 206);
        assert_eq!(kumpul, b"BBB");
        assert_eq!(
            content_type.as_deref(),
            Some("application/pdf"),
            "content_type={content_type:?} status={status} kumpul={kumpul:?}"
        );

        let request = rx.recv().await.unwrap().to_ascii_lowercase();
        assert!(
            request.contains("range: bytes=3-"),
            "header Range wajib terkirim: {request}"
        );
    });
}

#[test]
fn get_bytes_to_tanpa_offset_tidak_mengirim_range() {
    block_on(async {
        let (base, mut rx) = serve(vec![response("200 OK", &[], "isi")]).await;
        let client = RamaClient::new(MethodPolicy::ReadOnly, fast_config()).unwrap();
        let mut kumpul = Vec::new();
        let (status, _) = client
            .get_bytes_to(
                &format!("{base}/f.pdf"),
                0,
                &mut |p: &[u8]| -> std::io::Result<()> {
                    kumpul.extend_from_slice(p);
                    Ok(())
                },
            )
            .await
            .unwrap();
        assert_eq!(status, 200);
        assert_eq!(kumpul, b"isi");
        let request = rx.recv().await.unwrap().to_ascii_lowercase();
        assert!(
            !request.contains("range:"),
            "tanpa offset jangan ada Range: {request}"
        );
    });
}
