//! Tipe domain inti klien RAMA Unimal.
//!
//! Crate ini sengaja tidak bergantung pada Android maupun jaringan agar dapat
//! dikompilasi dan diuji di Linux biasa (lihat docs/ARCHITECTURE.md).

/// Versi semantik inti Rust (mengikuti versi workspace).
pub const CORE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Nama aplikasi sebagaimana dilaporkan ke pengguna.
pub const APP_NAME: &str = "RAMA UNIMAL";

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::CORE_VERSION;

    #[test]
    fn core_version_memiliki_tiga_komponen_numerik() {
        let parts: Vec<&str> = CORE_VERSION.split('.').collect();
        assert_eq!(parts.len(), 3, "versi inti harus berbentuk X.Y.Z");
        for part in parts {
            assert!(
                part.chars().all(|c| c.is_ascii_digit()) && !part.is_empty(),
                "komponen versi harus numerik: {part}"
            );
        }
    }
}
