//! Uji integrasi terhadap server RAMA **nyata** — memanggil fungsi yang
//! SAMA dengan yang dipakai APK (`browse_home`, `browse_index`,
//! `search_items`, `item_detail`) lewat jalur inti Rust penuh.
//!
//! Bawaan: **diabaikan** (`#[ignore]`) agar `cargo test --workspace` di CI
//! tetap tanpa jaringan. Jalankan manual lewat workflow `probe-app`
//! (`--ignored --test-threads=1` — jarak laju 1100 ms tiap klien).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

fn block_on<F: std::future::Future>(f: F) -> F::Output {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(f)
}

#[test]
#[ignore = "butuh jaringan ke rama.unimal.ac.id — jalankan via probe-app"]
fn beranda_nyata_terisi() {
    block_on(async {
        let feed = rama_ffi::browse_home().await.unwrap();
        assert!(!feed.latest.is_empty(), "karya terbaru kosong");
        assert!(
            !feed.top_downloads.is_empty() || !feed.top_authors.is_empty(),
            "tabel statistik kosong"
        );
    });
}

#[test]
#[ignore = "butuh jaringan ke rama.unimal.ac.id — jalankan via probe-app"]
fn indeks_kategori_nyata_terisi() {
    block_on(async {
        let tahun = rama_ffi::browse_index("year".to_string()).await.unwrap();
        assert!(!tahun.is_empty(), "indeks tahun kosong");
        let subjek = rama_ffi::browse_index("subjects".to_string())
            .await
            .unwrap();
        assert!(!subjek.is_empty(), "indeks subjek kosong");
    });
}

#[test]
#[ignore = "butuh jaringan ke rama.unimal.ac.id — jalankan via probe-app"]
fn pencarian_nyata_mengembalikan_karya() {
    block_on(async {
        let halaman = rama_ffi::search_items("panduan".to_string(), 0u32)
            .await
            .unwrap();
        assert!(!halaman.items.is_empty(), "pencarian 'panduan' kosong");
        assert!(
            halaman
                .items
                .iter()
                .take(5)
                .any(|item| !item.authors.is_empty() && item.year.is_some()),
            "lima hasil pertama tidak memuat pasangan penulis/tahun"
        );
    });
}

#[test]
#[ignore = "butuh jaringan ke rama.unimal.ac.id — jalankan via probe-app"]
fn pencarian_nyata_paginasi_offset_bekerja() {
    block_on(async {
        let hal1 = rama_ffi::search_items("panduan".to_string(), 0u32)
            .await
            .unwrap();
        assert!(!hal1.items.is_empty(), "halaman pertama 'panduan' kosong");
        // Offset halaman berikutnya diambil dari `next_offset` halaman
        // pertama — inilah perilaku `search_offset` terhadap server
        // sungguhan (tutup keterbatasan no.15; jalur APK memakai kode
        // yang sama). Kosong di halaman2 = sah (data habis); yang tak
        // sah: galat/panic atau id duplikat antar halaman.
        if let Some(offset) = hal1.next_offset {
            let hal2 = rama_ffi::search_items("panduan".to_string(), offset)
                .await
                .unwrap();
            // Offset harus BERGERAK: halaman2 tak boleh identik seluruhnya
            // dengan halaman1 (offset diabaikan = gagal). Tumpang-tindih
            // sebagian BOLEH — memang terjadi di server; lapisan aplikasi
            // menghapus duplikat (distinctBy id di SearchRoute).
            let ids1: std::collections::HashSet<String> =
                hal1.items.iter().map(|i| i.id.clone()).collect();
            let baru = hal2.items.iter().filter(|i| !ids1.contains(&i.id)).count();
            assert!(
                baru > 0 || hal2.items.is_empty(),
                "halaman2 identik halaman1 — offset diabaikan server"
            );
        }
    });
}

#[test]
#[ignore = "butuh jaringan ke rama.unimal.ac.id — jalankan via probe-app"]
fn pencarian_nyata_query_khusus_tak_gagal() {
    block_on(async {
        // Karakter khusus (&, kutip, non-ASCII) wajib lolos encoding
        // (percent-encoding via `query_pairs_mut`, D-022) tanpa galat
        // terhadap server sungguhan; isi hasil bebas (bisa kosong).
        for q in ["a & b", "kata \"dengan\" kutip", "café résumé"] {
            let hal = rama_ffi::search_items(q.to_string(), 0u32)
                .await
                .unwrap_or_else(|e| panic!("query {q:?} gagal: {e}"));
            let _ = hal;
        }
    });
}

#[test]
#[ignore = "butuh jaringan ke rama.unimal.ac.id — jalankan via probe-app"]
fn detail_nyata_memuat_json() {
    block_on(async {
        let detail = rama_ffi::item_detail("1".to_string()).await.unwrap();
        assert!(!detail.title.is_empty(), "judul detail kosong");
        assert!(!detail.files.is_empty(), "berkas item 1 tak terlihat");
    });
}

#[test]
#[ignore = "butuh jaringan ke rama.unimal.ac.id — jalankan via probe-app"]
fn unduh_dokumen_nyata_valid() {
    block_on(async {
        // Jalur unduh PENUH terhadap server nyata: detail → `file.url`
        // pertama → `download_document` (allowlist host, GET sopan, tulis
        // atomik) → bukti isi: byte > 0 dan kepala `%PDF` (jangan-jangan
        // tautan berubah jadi halaman error pun ketahuan di sini).
        let detail = rama_ffi::item_detail("1".to_string()).await.unwrap();
        let berkas = detail.files.first().expect("item1 tanpa berkas");
        let dest = std::env::temp_dir().join("probe-unduh.pdf");
        let tujuan = dest.to_string_lossy().into_owned();
        let hasil = rama_ffi::download_document(berkas.url.clone(), tujuan)
            .await
            .unwrap();
        assert!(hasil.bytes > 0, "nol byte terunduh");
        let isi = std::fs::read(&dest).unwrap_or_default();
        assert!(
            isi.starts_with(b"%PDF"),
            "kepala bukan %PDF: {:?}",
            &isi[..isi.len().min(8)]
        );
        let _ = std::fs::remove_file(&dest);
    });
}
