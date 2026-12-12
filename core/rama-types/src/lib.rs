//! Tipe domain inti klien RAMA Unimal.
//!
//! Crate ini sengaja tidak bergantung pada Android maupun jaringan agar dapat
//! dikompilasi dan diuji di Linux biasa (lihat docs/ARCHITECTURE.md).

/// Versi semantik inti Rust (mengikuti versi workspace).
pub const CORE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Nama aplikasi sebagaimana dilaporkan ke pengguna.
pub const APP_NAME: &str = "RAMA UNIMAL";

// ── DTO bersama (F3): dipakai rama-browse/rama-search dan diekspor lewat FFI ──

/// Ringkasan satu karya untuk daftar (beranda/jelajah/pencarian).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ItemSummary {
    /// Nomor eprint, mis. "110".
    pub id: String,
    pub title: String,
    pub authors: Vec<String>,
    pub year: Option<i32>,
    /// Subjek utama bila halaman menyebutkannya.
    pub subject: Option<String>,
}

/// Entri kategori jelajah (tahun/subjek/divisi/penulis) dengan jumlah karya.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BrowseEntry {
    pub label: String,
    pub count: u32,
    /// Tautan relatif/absolut menuju daftar kategori itu.
    pub href: String,
}

/// Satu halaman hasil pencarian.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SearchPage {
    pub items: Vec<ItemSummary>,
    /// Offset halaman berikutnya (server RAMA mendukung `search_offset`).
    pub next_offset: Option<u32>,
}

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
