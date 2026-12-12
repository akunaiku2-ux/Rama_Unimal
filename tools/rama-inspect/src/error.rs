//! Tipe galat bersama untuk seluruh alat inspeksi.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("permintaan HTTP gagal: {0}")]
    Http(#[from] reqwest::Error),

    #[error("IO: {0}")]
    Io(#[from] std::io::Error),

    #[error("regex: {0}")]
    Regex(#[from] regex::Error),

    #[error("metode {0} tidak diizinkan kebijakan klien")]
    MethodNotAllowed(String),

    #[error("batas permintaan ({0}) tercapai — inspeksi dihentikan sopan")]
    BudgetExceeded(usize),

    #[error("server membalas HTTP {status} untuk {url} setelah backoff habis")]
    HttpStatus { url: String, status: u16 },

    #[error("selector CSS tidak valid: {0}")]
    Selector(String),

    #[error("form login tidak ditemukan atau nama field tidak dikenal")]
    AuthFormMissing,

    #[error("kredensial uji tidak tersedia (RAMA_TEST_USER / RAMA_TEST_PASS)")]
    CredentialsMissing,

    #[error("login ditolak server (form muncul kembali setelah POST)")]
    LoginRejected,

    #[error("argumen tidak dikenal: {0}")]
    Usage(String),
}

pub type Result<T> = std::result::Result<T, Error>;
