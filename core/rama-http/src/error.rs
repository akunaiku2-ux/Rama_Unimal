//! Galat bertipe untuk klien HTTP inti.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("permintaan HTTP gagal: {0}")]
    Http(reqwest::Error),

    /// Waktu permintaan habis (timeout total/koneksi).
    #[error("waktu permintaan habis")]
    Timeout,

    /// Resolusi nama host gagal (DNS).
    #[error("nama host tidak ditemukan (DNS)")]
    Dns,

    /// TLS/sertifikat ditolak (termasuk jam perangkat tak tepat).
    #[error("TLS/sertifikat ditolak")]
    Tls,

    #[error("IO: {0}")]
    Io(#[from] std::io::Error),

    #[error("metode {0} tidak diizinkan kebijakan klien")]
    MethodNotAllowed(String),

    #[error("batas permintaan ({0}) tercapai — permintaan berhenti sopan")]
    BudgetExceeded(usize),

    #[error("server membalas HTTP {status} untuk {url} setelah backoff habis")]
    HttpStatus { url: String, status: u16 },

    #[error("gerbang konkurensi tertutup")]
    GateClosed,

    #[error("respons rentang byte tidak sesuai untuk {0}")]
    InvalidRangeResponse(String),
}

/// Klasifikasi galat reqwest: DNS / TLS / timeout / lainnya — penyebab
/// dipertahankan sampai lapis UI (D-033).
fn klasifikasi_reqwest(e: reqwest::Error) -> Error {
    if e.is_timeout() {
        return Error::Timeout;
    }
    let mut teks = e.to_string().to_lowercase();
    let mut src = std::error::Error::source(&e);
    while let Some(x) = src {
        teks.push(' ');
        teks.push_str(&x.to_string().to_lowercase());
        src = x.source();
    }
    if teks.contains("lookup address")
        || teks.contains("failed to lookup")
        || teks.contains("no such host")
        || teks.contains("dns error")
    {
        return Error::Dns;
    }
    if teks.contains("certificate")
        || teks.contains("not valid yet")
        || teks.contains("unknown issuer")
        || teks.contains("certexpired")
        || teks.contains("certnotvalidyet")
    {
        return Error::Tls;
    }
    if teks.contains("timed out") || teks.contains("timeout") {
        return Error::Timeout;
    }
    Error::Http(e)
}

impl From<reqwest::Error> for Error {
    fn from(e: reqwest::Error) -> Self {
        klasifikasi_reqwest(e)
    }
}

pub type Result<T> = std::result::Result<T, Error>;
