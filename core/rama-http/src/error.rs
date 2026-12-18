//! Galat bertipe untuk klien HTTP inti.

use thiserror::Error;

#[derive(Error)]
pub enum Error {
    // reqwest::Error dapat menyimpan URL permintaan; jangan tampilkan detail mentah.
    #[error("permintaan HTTP gagal")]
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

    // URL tetap tersedia secara internal untuk diagnosis terkontrol, tetapi
    // tidak boleh keluar melalui Display/Debug karena query dapat berisi token.
    #[error("server membalas HTTP {status} setelah backoff habis")]
    HttpStatus { url: String, status: u16 },

    #[error("gerbang konkurensi tertutup")]
    GateClosed,

    #[error("respons rentang byte tidak sesuai")]
    InvalidRangeResponse(String),
}

impl std::fmt::Debug for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Http(_) => f.write_str("Http(<detail disamarkan>)"),
            Self::Timeout => f.write_str("Timeout"),
            Self::Dns => f.write_str("Dns"),
            Self::Tls => f.write_str("Tls"),
            Self::Io(error) => f.debug_tuple("Io").field(&error.kind()).finish(),
            Self::MethodNotAllowed(method) => {
                f.debug_tuple("MethodNotAllowed").field(method).finish()
            }
            Self::BudgetExceeded(limit) => f.debug_tuple("BudgetExceeded").field(limit).finish(),
            Self::HttpStatus { status, .. } => f
                .debug_struct("HttpStatus")
                .field("status", status)
                .finish_non_exhaustive(),
            Self::GateClosed => f.write_str("GateClosed"),
            Self::InvalidRangeResponse(_) => f.write_str("InvalidRangeResponse(<URL disamarkan>)"),
        }
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_dan_debug_galat_http_tidak_mencetak_url_rahasia() {
        let url = "https://rama.unimal.ac.id/file.pdf?token=RAHASIA";
        let error = Error::HttpStatus {
            url: url.to_string(),
            status: 503,
        };
        assert!(!error.to_string().contains("RAHASIA"));
        assert!(!format!("{error:?}").contains("RAHASIA"));

        let range = Error::InvalidRangeResponse(url.to_string());
        assert!(!range.to_string().contains("RAHASIA"));
        assert!(!format!("{range:?}").contains("RAHASIA"));
    }
}
