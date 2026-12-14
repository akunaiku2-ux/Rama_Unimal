//! Regresi **jalur FFI penuh** (D-035): memanggil scaffolding UniFFI persis
//! seperti bindings Kotlin di perangkat — dari thread OS **tanpa runtime
//! Tokio** — lalu `rust_future_poll` di thread itu.
//!
//! Kenapa uji ini ada: uji in-process (panggil `async fn` langsung) selalu
//! berjalan di dalam runtime sehingga bug "there is no reactor running"
//! tidak pernah terlihat di CI. Lapisan yang diuji di sini:
//!
//! 1. `uniffi_rama_ffi_fn_func_browse_home` — wrapper eksternal async export
//!    (membuat handle future, aman dipanggil dari mana pun);
//! 2. `ffi_rama_ffi_rust_future_poll_rust_buffer` — pemanggilan pertama dari
//!    thread tanpa runtime: tanpa `async_runtime = "tokio"` (D-035) langkah
//!    ini **panic "no reactor"** di perangkat;
//! 3. kontinuasi (`RustFutureContinuationCallback`) terpanggil oleh sisi
//!    Rust lewat driver fallback — bukti mekanisme kebangkitan bekerja;
//! 4. `cancel` + `free` menutup future dengan rapi.
//!
//! Tidak ada klaim hasil konten situs: uji ini hanya membuktikan **mesin
//! FFI-nya hidup** di kondisi perangkat (network boleh gagal — tak masalah).

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

#[test]
fn scaffolding_ffi_penuh_dari_thread_tanpa_runtime_tokio() {
    static TERBANGUN: AtomicBool = AtomicBool::new(false);

    extern "C" fn kontinuasi(_data: u64, _state: uniffi::RustFuturePoll) {
        TERBANGUN.store(true, Ordering::SeqCst);
    }

    // Thread BERSIH: mensimulasikan thread pemanggil Kotlin (tanpa runtime).
    let hasil = std::thread::spawn(|| {
        assert!(
            tokio::runtime::Handle::try_current().is_err(),
            "thread uji harus benar-benar tanpa runtime Tokio"
        );

        // (1) Wrapper eksternal async export — dipanggil bindings Kotlin.
        let handle = rama_ffi::uniffi_rama_ffi_fn_func_browse_home();

        // (2) Poll pertama DI THREAD INI — tanpa `async_runtime = "tokio"`
        // ini panik "there is no reactor running" (akar bug v1.0.3).
        unsafe {
            rama_ffi::ffi_rama_ffi_rust_future_poll_rust_buffer(handle.clone(), kontinuasi, 0);
        }

        // (3) Kontinuasi wajib terpanggil (Ready langsung atau Wake saat
        // driver fallback membangunkan future). Batas15 dtk > timeout
        // jaringan bawaan (connect8 dtk, browse10 dtk — D-031/D-032).
        let batas = Instant::now() + Duration::from_secs(15);
        while !TERBANGUN.load(Ordering::SeqCst) {
            assert!(
                Instant::now() < batas,
                "kontinuasi tak pernah terpanggil — mesin kebangkitan FFI mati"
            );
            std::thread::sleep(Duration::from_millis(20));
        }

        // (4) Tutup dengan rapi: cancel (kontinuasi tersisa dipanggil
        // Ready) lalu free.
        unsafe {
            rama_ffi::ffi_rama_ffi_rust_future_cancel_rust_buffer(handle.clone());
            rama_ffi::ffi_rama_ffi_rust_future_free_rust_buffer(handle);
        }
    })
    .join();

    // Sampaikan pesan panik thread uji lewat `assert!` (tanpa
    // `unwrap`/`expect`/`panic!` — pola seragam dengan lint workspace).
    let detail = match &hasil {
        Ok(()) => String::new(),
        Err(err) => err
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| err.downcast_ref::<&str>().map(|s| (*s).to_string()))
            .unwrap_or_else(|| "panic tanpa pesan".to_string()),
    };
    assert!(hasil.is_ok(), "panik di thread uji FFI: {detail}");
}
