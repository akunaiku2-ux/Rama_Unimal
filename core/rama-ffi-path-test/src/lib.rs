//! Harness uji jalur FFI (D-035) — lihat `tests/ffi_device_path.rs`.
//!
//! Crate ini sengaja tidak mewarisi `[lints] workspace = true`
//! (alasan lengkap di `Cargo.toml`): uji harus memakai blok `unsafe`
//! untuk memanggil wrapper scaffolding UniFFI, sementara workspace
//! melarang `unsafe` pada kode produksi.
