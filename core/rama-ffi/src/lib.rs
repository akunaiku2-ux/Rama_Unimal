//! Permukaan FFI (UniFFI) antara inti Rust dan aplikasi Android.
//!
//! Aturan:
//! - Tidak ada `panic` yang boleh melintasi batas FFI; setiap kegagalan
//!   dikembalikan sebagai error bertipe (`uniffi::Error`).
//! - DTO yang diekspor harus sederhana (lihat docs/ARCHITECTURE.md).

use rama_types::CORE_VERSION;

/// Mengembalikan versi semantik inti Rust, mis. "0.1.0".
#[uniffi::export]
pub fn core_version() -> String {
    CORE_VERSION.to_owned()
}

uniffi::setup_scaffolding!();
