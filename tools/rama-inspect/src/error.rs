//! Tipe galat bersama untuk seluruh alat inspeksi.

use thiserror::Error;

#[derive(Error)]
pub enum Error {
    // reqwest::Error dapat menyimpan URL lengkap termasuk query/token.
    #[error("permintaan HTTP gagal")]
    Http(reqwest::Error),

    #[error("IO: {0}")]
    Io(#[from] std::io::Error),

    #[error("regex tidak valid")]
    Regex(#[from] regex::Error),

    #[error("metode {0} tidak diizinkan kebijakan klien")]
    MethodNotAllowed(String),

    #[error("batas permintaan ({0}) tercapai — inspeksi dihentikan sopan")]
    BudgetExceeded(usize),

    #[error("server membalas HTTP {status} setelah backoff habis")]
    HttpStatus { url: String, status: u16 },

    #[error("selector CSS tidak valid")]
    Selector(String),

    #[error("kredensial uji tidak tersedia (RAMA_TEST_USER / RAMA_TEST_PASS)")]
    CredentialsMissing,

    #[error("login ditolak server (form muncul kembali setelah POST)")]
    LoginRejected,

    #[error("argumen penggunaan tidak valid")]
    Usage(String),
}

impl std::fmt::Debug for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Http(_) => f.write_str("Http(<detail disamarkan>)"),
            Self::Io(error) => f.debug_tuple("Io").field(&error.kind()).finish(),
            Self::Regex(_) => f.write_str("Regex(<pola disamarkan>)"),
            Self::MethodNotAllowed(method) => {
                f.debug_tuple("MethodNotAllowed").field(method).finish()
            }
            Self::BudgetExceeded(limit) => f.debug_tuple("BudgetExceeded").field(limit).finish(),
            Self::HttpStatus { status, .. } => f
                .debug_struct("HttpStatus")
                .field("status", status)
                .finish_non_exhaustive(),
            Self::Selector(_) => f.write_str("Selector(<selector disamarkan>)"),
            Self::CredentialsMissing => f.write_str("CredentialsMissing"),
            Self::LoginRejected => f.write_str("LoginRejected"),
            Self::Usage(_) => f.write_str("Usage(<argumen disamarkan>)"),
        }
    }
}

impl From<reqwest::Error> for Error {
    fn from(error: reqwest::Error) -> Self {
        Self::Http(error)
    }
}

pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_dan_debug_galat_inspeksi_tidak_mencetak_url_rahasia() {
        let url = "https://rama.unimal.ac.id/cgi/login?csrf_token=RAHASIA";
        let error = Error::HttpStatus {
            url: url.to_string(),
            status: 503,
        };
        assert!(!error.to_string().contains("RAHASIA"));
        assert!(!format!("{error:?}").contains("RAHASIA"));

        let usage = Error::Usage(url.to_string());
        assert!(!usage.to_string().contains("RAHASIA"));
        assert!(!format!("{usage:?}").contains("RAHASIA"));
    }
}
