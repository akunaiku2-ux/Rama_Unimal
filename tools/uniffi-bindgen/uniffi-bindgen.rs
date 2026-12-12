//! Pembungkus tipis `uniffi::uniffi_bindgen_main()` (lihat manual UniFFI,
//! "Creating the bindgen binary"). Dipakai dari CI:
//! `cargo run -p uniffi-bindgen -- generate --library <lib> --language kotlin`.

fn main() {
    uniffi::uniffi_bindgen_main();
}
