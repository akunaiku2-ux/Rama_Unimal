//! Galat bertipe untuk klien HTTP inti.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("permintaan HTTP gagal: {0}")]
    Http(#[from] reqwest::Error),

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
}

pub type Result<T> = std::result::Result<T, Error>;
