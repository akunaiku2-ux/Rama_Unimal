# Keterbatasan

Dokumen ini mencatat celah dan klaim yang **belum** terbukti. Diperbarui setiap
fase. Tidak ada placeholder; setiap butir menyatakan keadaan sebenarnya.

## Umum

1. **F0–F6 lulus; F7 (audit keamanan — PR #34, squash `4616dd5`) selesai;
   F8–F9 belum.**
   EPUB, ringkasan AI, dan optimasi ukuran lanjutan menyusul; belum ada
   rilis. Detail F2: seluruh layar memakai **fixture dummy fiktif** — tidak ada
   data server di UI; pengaturan tampilan belum persisten (sesi saja);
   membuka detail dari Jelajah mengosongkan state drill-down kategori;
   tombol unduh/kutip/masuk dinonaktifkan dengan catatan jujur di layar.
2. **Sisa temuan audit F7** (rincian di [SECURITY_AUDIT.md](SECURITY_AUDIT.md)):
   F-01 (baris `SecureStore` di SECURITY.md tak sesuai implementasi —
   keputusan penyesuaian kata di tangan pemilik), F-04 (jalur dump
   classpath Gradle), F-05 (login e2e ber-kredensial belum dari CI),
   F-06 (aturan R8/WebView release `[HIPOTESIS]`), F-07
   (`APK_SCAN_FORBIDDEN` belum dipasang di workflow).
3. **Metrik perangkat belum ada** — semua angka perangkat berlabel
   `[BELUM DIVERIFIKASI DI PERANGKAT]` (lihat PERFORMANCE.md).

## Build & CI

4. **Build release (R8) belum pernah berjalan.** Aturan
   `consumer-rules.pro` (UniFFI/JNA) adalah `[HIPOTESIS]` sampai F8;
   ukuran rilis per ABI juga belum diketahui (batas < 15 MB diuji di F8).
5. **Pengecualian WebView pada APK debug (D-013):** `androidx.core` memuat
   `LinkifyCompat` yang merujuk `android.webkit.WebView`. APK debug selalu
   memuat rujukan ini; APK release harus bebas setelah R8 — diverifikasi di F8.
   Pemindaian tetap gagal untuk rujukan apa pun selain kelas tersebut.
6. **`verification-metadata.xml`** dihasilkan dari resolusi run
   48917397773. Bila konfigurasi dependensi berubah dan verifikasi Gradle
   gagal, metadata harus dibangkitkan ulang (langkah CI
   `--write-verification-metadata` otomatis aktif kembali bila berkas dihapus).
7. **Dump classpath Gradle** (`:app:dependencies`) tidak tersimpan sebagai
   artefak pada run saat ini (jalur keluaran keliru); versi dikonfirmasi lewat
   `verification-metadata.xml` sebagai gantinya.
8. **Runner belum pernah menghubungi `rama.unimal.ac.id`** — ketersediaan
   jaringan dari CI untuk F1 belum teruji.

## Inspeksi RAMA (persiapan F1)

9. **`robots.txt` melarang `/cgi/`**, mencakup OAI-PMH, AJAX, dan pencarian.
   Kebijakan proyek menaatinya; cakupan inspeksi F1 bergantung pada keputusan
   pemilik (tercatat di STATUS.md — pertanyaan terbuka 1).
10. **Laporan terautentikasi** (dashboard, login) terbatas pada struktur
    saja; tidak ada dump mentah. Perilaku `Full-text.pdf` terbatas hanya bila
    diizinkan lingkungan uji.

## Keterbatasan alat agen

11. Log/artefak Actions hanya dapat dibaca lewat outbox git notes; bila job
    report gagal mendorong notes, riwayat run itu hilang bagi agen.
12. Token GitHub berakhir 2026-12-12 08:45 UTC — sesi lanjutan mungkin
    memerlukan sambung-ulang.
13. Pemeriksaan lokal `cargo clippy`/`test` tidak dapat dijalankan agen
    (tanpa akses indeks crates.io); kepatuhan Rust dibuktikan oleh CI saja.

## F3 — crate inti

14. `ItemSummary` dari parser F3 (`rama-browse`/`rama-search`) belum memuat
    penulis/tahun/subjek — struktur teks listing tidak tercatat dalam
    sanitasi laporan F1; diisi kosong sampai fixture halaman nyata di F4/F5
    (D-020).
15. Pagination pencarian memakai parameter `search_offset` yang diambil dari
    tautan halaman hasil; perilaku halaman berikutnya belum diuji dari
    aplikasi terhadap server sungguhan (uji F3 = server lokal in-process)
    [HIPOTESIS].
16. URL detail kategori selain tahun (`/view/subjects/<id>.html`,
    `/view/divisions/<id>.html`) belum diverifikasi [HIPOTESIS].
17. Penyimpanan item (`rama-store`) JSON tanpa enkripsi di luar sandbox
    aplikasi, tanpa backup/sinkronisasi (D-018).
18. `rama-account` hanya mengekstrak struktur navigasi dashboard; tidak ada
    ekstraksi data pribadi (aturan: isi terautentikasi tidak dicetak).
19. `verify` autentikasi (`rama-auth`) menilai tantangan/hasil; belum ada
    uji terhadap server sungguhan dari CI (alur live hanya workflow manual).

## F5 — baca PDF

20. Zoom pembaca bersifat dasar: skala 1–4× dari titik sentuh, tetapi
    geser-pijah (pan) saat zoom > 1 belum aktif — gambar tetap terpusat
    (TODO di `ReaderRoute.kt`).
21. Halaman dirender ulang setiap navigasi/resize tanpa cache bitmap LRU;
    pemakaian memori per halaman = lebar × tinggi × 4 byte (ARGB) dan
    `PdfRenderer` wajib diakses dari satu thread saja.
22. Satu-satunya PDF yang dapat diunduh pembaca adalah PDF contoh dengan
    URL tetap hasil inspeksi F1 (allowlist host RAMA, D-023); belum ada
    pemilihan berkas pengguna, file picker, maupun kaitan PDF-per-item
    (semua item membuka PDF contoh yang sama).
23. Tombol "Unduh" dan "Kutip" di layar detail tetap nonaktif (fixture);
    ekspor sitasi menunggu F lanjutan sesuai D-019.
24. EPUB dan ringkasan AI belum dikerjakan (urutan pemilik: PDF dahulu,
    D-021).
25. Kecepatan render PDF, waktu unduh jaringan nyata, dan konsumsi memori
    pembaca: `[BELUM DIVERIFIKASI DI PERANGKAT]` — rencana di
    `DEVICE_TEST_PLAN.md` skenario 6–7.

## F6 — akun/login

26. **Sesi login tidak dipersist** — klien login dibuat baru per
    panggilan; status hanya hidup di memori UI (`LoginModel`). Perangkat
    kehilangan memori komposisi kembali ke layar masuk.
27. **Tautan dashboard tidak menavigasi** — daftar F6 menampilkan label
    + href sebagai teks baca-saja; membuka halaman akun terautentikasi
    butuh lapisan navigasi yang sengaja tidak dibangun (tanpa WebView).
28. **Uji login end-to-end ke `rama.unimal.ac.id` belum dijalankan dari
    CI** — uji F6 memakai server lokal in-process; validasi dengan
    kredensial asli = ranah pemilik/perangkat
    (`[BELUM DIVERIFIKASI DI PERANGKAT]`).
