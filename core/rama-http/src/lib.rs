//! Klien HTTP sopan inti — aturan jaringan proyek (docs/ARCHITECTURE.md).
//!
//! Crate ini tidak bergantung pada Android; seluruh kebijakan (laju, anggaran,
//! backoff, allowlist metode) diuji sebagai unit dan lewat server uji lokal
//! di dalam proses (tanpa jaringan eksternal).

pub mod client;
pub mod error;

pub use client::{
    backoff_duration, ClientConfig, Fetched, FetchedBytes, MethodPolicy, RamaClient,
};
pub use error::{Error, Result};
