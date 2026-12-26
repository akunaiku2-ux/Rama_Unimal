# Keterbatasan

Dokumen ini mencatat celah dan klaim yang **belum** terbukti. Diperbarui setiap
fase. Tidak ada placeholder; setiap butir menyatakan keadaan sebenarnya.

## Umum

1. **F0–F8 lulus; F9 (rilis resmi — `release.yml`, rentang rilis
   [v0.1.0 … v1.0.10](https://github.com/akunaiku2-ux/Rama_Unimal/releases))
   selesai.**
   Pembaca EPUB lokal kini tersedia untuk EPUB 2/3 berstruktur OPF/spine;
   optimasi ukuran lanjutan menyusul; ringkasan ekstraktif lokal sudah tersedia tanpa mengirim data. Status F2
   diperbarui (D-030): sejak **v0.1.2** seluruh layar memakai **data nyata**
   inti Rust (fixture hanya untuk uji JVM); tombol unduh berkas dan login
   akun **aktif**; tombol **kutip (BibTeX) masih nonaktif** (ekspor sitasi
   menyusul); tab **Tersimpan kini nyata** (daftar PDF terunduh + hapus);
   pengaturan tampilan dipersist lokal di sandbox aplikasi dan pulih setelah
   proses mati; pembukaan detail dari Jelajah mempertahankan state drill-down.
2. **Sisa temuan audit F7** (rincian di [SECURITY_AUDIT.md](SECURITY_AUDIT.md)):
   F-01 (baris `SecureStore` di SECURITY.md tak sesuai implementasi —
   keputusan penyesuaian kata di tangan pemilik) dan F-05 (login e2e
   ber-kredensial belum dari CI) masih terbuka; F-04 (jalur dump
   classpath), F-06 (WebView/keep-rule release), dan F-07
   (`APK_SCAN_FORBIDDEN`) **diselesaikan pada F8**.
3. **Metrik perangkat belum ada** — semua angka perangkat berlabel
   `[BELUM DIVERIFIKASI DI PERANGKAT]` (lihat PERFORMANCE.md).

## Build & CI

4. **Keep-rule pernah salah set — ditemukan pascarilis (D-029).** Pada
   v0.1.0 `consumerProguardFiles` belum terpasang sehingga R8 membuang
   130 kelas JNA + 116 kelas uniffi (bukti `usage.txt` run 49103875487)
   → panggilan FFI pertama force close. Diperbaiki di v0.1.1 dengan
   pemeriksaan kelas penanda di CI; ukuran rilis tetap 6,34 / 4,57 MB
   (< 15 MB). Pemuatan binding pada runtime masih `[HIPOTESIS]`.
5. **Pengecualian WebView pada APK debug (D-013):** `androidx.core` memuat
   `LinkifyCompat` yang merujuk `android.webkit.WebView`. APK debug selalu
   memuat rujukan ini; **APK release terverifikasi bebas** (pemindaian
   ketat tanpa pengecualian — run 49089287783). Pemindaian debug tetap
   gagal untuk rujukan apa pun selain kelas tersebut.
6. **`verification-metadata.xml`** dihasilkan dari resolusi run
   48917397773. Bila konfigurasi dependensi berubah dan verifikasi Gradle
   gagal, metadata harus dibangkitkan ulang (langkah CI
   `--write-verification-metadata` otomatis aktif kembali bila berkas dihapus).
7. **Dump classpath Gradle** (`:app:dependencies`) tidak tersimpan sebagai
   artefak pada run saat ini (jalur keluaran keliru); versi dikonfirmasi lewat
   `verification-metadata.xml` sebagai gantinya.
8. **Jaringan CI → `rama.unimal.ac.id` TERBUKTI** oleh `probe-app`
   (diagnosa DNS/HTTP/TLS + uji fungsi server-nyata; contoh run
   [49261823417](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49261823417)
   6/6 lulus, 2026-12-14) — klaim F1 "belum pernah menghubungi" tak lagi
   berlaku. Sisa: keberhasilan `inspect-*` tetap bergantung keputusan
   pemilik + kondisi jaringan saat dispatch manual.

## Inspeksi RAMA (persiapan F1)

9. **`robots.txt` melarang `/cgi/`**, mencakup OAI-PMH, AJAX, dan pencarian.
   Kebijakan proyek menaatinya; cakupan inspeksi F1 bergantung pada keputusan
   pemilik (tercatat di STATUS.md — pertanyaan terbuka 1).
10. **Laporan terautentikasi** (dashboard, login) terbatas pada struktur
    saja; tidak ada dump mentah. Perilaku `Full-text.pdf` terbatas hanya bila
    diizinkan lingkungan uji.

## Keterbatasan alat agen

11. Log penuh/artefak Actions hanya dapat dibaca lewat outbox git notes;
    anotasi check-run (`check-runs/<id>/annotations`) hanya membawa
    cuplikan galat terpilih. Bila job report gagal mendorong notes,
    riwayat run itu hilang bagi agen.
12. Token GitHub dinyatakan berakhir 2026-12-12 08:45 UTC, namun operasi
    git/gh terbukti masih berfungsi pada 2026-12-14 — bila kedaluwarsa di
    sesi lanjutan, sambung-ulang diperlukan.
13. Pemeriksaan lokal `cargo clippy`/`test` tidak dapat dijalankan agen
    (tanpa akses indeks crates.io); kepatuhan Rust dibuktikan oleh CI saja.

## F3 — crate inti

14. `ItemSummary` dari parser F3 (`rama-browse`/`rama-search`) kini memuat
    penulis/tahun untuk baris hasil nyata (`tr.ep_search_result`,
    `span.person_name`, dan tahun polos; D-020). Halaman tanpa penanda baris
    itu tetap memakai fallback tanpa penulis/tahun agar parser tidak
    mengarang metadata dari teks bebas; `subject` tidak ada di listing.
15. Pagination pencarian memakai parameter `search_offset` yang diambil dari
    tautan halaman hasil. **Teruji terhadap server sungguhan** lewat uji
    `pencarian_nyata_paginasi_offset_bekerja` (probe-app run
    [49251862133](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49251862133)
    — 5/5 lulus): offset **bergerak** (halaman2 ≠ halaman1), tetapi server
    kadang menindihkan `id` antar halaman — lapisan aplikasi menghapus
    duplikat (`distinctBy id` di SearchRoute, mencegah key LazyColumn ganda).
    Sisa: verifikasi perilaku yang sama **dari perangkat** [BELUM DIUJI DI
    PERANGKAT].
16. URL detail kategori selain tahun (`/view/subjects/<id>.html`,
    `/view/divisions/<id>.html`) belum diverifikasi [HIPOTESIS].
17. Penyimpanan item (`rama-store`) JSON tanpa enkripsi di luar sandbox
    aplikasi, tanpa backup/sinkronisasi (D-018).
18. `rama-account` hanya mengekstrak struktur navigasi dashboard; tidak ada
    ekstraksi data pribadi (aturan: isi terautentikasi tidak dicetak).
19. `verify` autentikasi (`rama-auth`) menilai tantangan/hasil; belum ada
    uji terhadap server sungguhan dari CI (alur live hanya workflow manual).

## F5 — baca PDF

20. Zoom pembaca: skala 1–4× dengan **asal tengah** (centroid pinch belum
    diikuti). Geser-pijah (pan) saat zoom > 1 **sudah aktif** dengan batas
    tepi viewport dan reset otomatis saat zoom kembali 1 / ganti halaman
    (perilaku gesture = [BELUM DIVERIFIKASI DI PERANGKAT]).
21. Halaman dirender ulang setiap navigasi/resize tanpa cache bitmap LRU;
    pemakaian memori per halaman = lebar × tinggi × 4 byte (ARGB) dan
    `PdfRenderer` wajib diakses dari satu thread saja.
22. Unduh PDF **sudah per-bkas** dari layar detail (`file.url`, allowlist
    host RAMA, D-023) dan dibuka lewat pembaca bawaan — **teruji end-to-end
    dari CI** terhadap server nyata (probe
    [49270150949](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49270150949):
    `file.url` → `download_document` → byte > 0 + kepala `%PDF`). File picker kini menerima PDF/EPUB lokal ke sandbox dengan batas 64 MiB,
    signature dasar, nama aman, dan penulisan parsial atomik. PDF contoh
    ber-URL-tetap (hasil inspeksi F1) tetap berfungsi sebagai berkas contoh
    mandiri di layar pembaca.
23. Tombol "Unduh PDF" (per-bkas, dan "Baca PDF") **sudah aktif** dengan
    status sibuk + pesan galat. Tombol "Kutip (BibTeX)" juga aktif: inti
    Rust `rama-cite` membentuk sitasi dari metadata detail dan UI menyalinnya
    ke clipboard tanpa jaringan tambahan.
24. Ringkasan otomatis kini tersedia secara **ekstraktif lokal** dari abstrak
    (maksimal tiga kalimat/600 karakter), deterministik dan tanpa mengirim
    data. Ini sengaja tidak dilabeli AI generatif. Pembaca EPUB lokal tersedia tanpa WebView dan tanpa jaringan setelah unduhan;
    dukungannya berfokus pada teks XHTML di urutan spine (CSS kompleks, DRM,
    audio/video, skrip, dan tata letak tetap tidak dijalankan). Katalog nyata
    yang terverifikasi saat ini menyediakan PDF/dokumen biasa, sehingga alur
    EPUB server-nyata belum dapat diklaim.
25. Kecepatan render PDF, waktu unduh jaringan nyata, dan konsumsi memori
    pembaca: `[BELUM DIVERIFIKASI DI PERANGKAT]` — rencana di
    `DEVICE_TEST_PLAN.md` skenario 6–7.

## F6 — akun/login

26. **Sesi login tidak dipersist lintas proses** demi tidak menyimpan
    kredensial. `LoginModel` kini dihoist ke akar aplikasi sehingga status
    login tetap hidup saat pengguna berpindah tab/layar selama proses yang
    sama; setelah proses mati pengguna wajib login kembali.
27. **Tautan dashboard tidak menavigasi** — daftar F6 menampilkan label
    + href sebagai teks baca-saja; membuka halaman akun terautentikasi
    butuh lapisan navigasi yang sengaja tidak dibangun (tanpa WebView).
28. **Uji login end-to-end ke `rama.unimal.ac.id` belum dijalankan dari
    CI** — uji F6 memakai server lokal in-process; validasi dengan
    kredensial asli = ranah pemilik/perangkat
    (`[BELUM DIVERIFIKASI DI PERANGKAT]`).

## F8 — rilis

29. Build CI non-tag dapat memakai keystore sementara; **rilis resmi tag
   memakai keystore pemilik** bila secret tersedia. v1.0.11 terbukti dibangun dan diverifikasi pada run 51787349529;
   rangkaian rilis memakai sidik jari pemilik yang konsisten sejak run 51760508123 dengan sidik jari yang sama seperti rilis
   sebelumnya. Build lokal tanpa environment penandatangan tetap unsigned.
30. **Anggaran debug ≤ 14,5 MB (D-022) terlampaui** — kini 17,94 MB
   arm64 / 16,17 MB v7a (run 49089287783) `[HIPOTESIS]` akibat perubahan
   toolchain/isi; tak memengaruhi gerbang rilis, telusuri pada F9.

## F9 — rilis

31. **Skema versi rilis:** `versionName = X.Y.Z` dari tag,
    `versionCode = X*10000 + Y*100 + Z` (v0.1.0 → 100). Tag selanjutnya
    wajib `vX.Y.Z` menaik — versionCode tidak boleh mundur.
32. **Tag `v0.1.0` menunjuk `3de60e5`** — dokumen bukti F9 (bagian STATUS
    ini) masuk main setelah tag; artefak rilis tidak memuat dokumen ini.
33. **Uji perangkat pertama (pemilik, v0.1.0, 2026-12-13)** —
    `[HASIL-PERANGKAT]`: (a) force close tab Akun dan setelah "unduh pdf
    contoh" → akar = keep-rule inert (D-029), diperbaiki pada v0.1.1;
    (b) **Jelajah masih fixture** — daftar tahun/subjek/divisi/penulis
    memuat data fiktif (±2 karya per tahun, beberapa penulis); data nyata
    dari RAMA menyusul sebagai pekerjaan terpisah; (c) sidik jari APK dan
    jalur pembaruan install-menimpa belum dilaporkan; login e2e (F-05)
    dan metrik `DEVICE_TEST_PLAN.md` masih menunggu.
