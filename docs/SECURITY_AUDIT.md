> **Catatan status (2026-12-18):** dokumen ini adalah audit historis fase F7 pada 2026-12-13. Untuk status dan temuan repositori terkini, gunakan [REPO_AUDIT.md](REPO_AUDIT.md). Pernyataan F-01/F-05 di bawah harus dibaca sebagai kondisi historis pada saat audit F7; F-01 kemudian dikoreksi pada PR #102.

# Audit keamanan — F7

- **Tanggal:** 2026-12-13
- **Ruang lingkup:** aplikasi RAMA UNIMAL, repositori, dan alur CI. Masalah
  pada layanan RAMA itu sendiri di luar lingkup (SECURITY.md → "Jangkauan").
- **Metode:** inspeksi kode dan dokumen `[TERVERIFIKASI-KODE]`,
  bukti CI `[HASIL-CI]`, rujukan dokumen `[DARI-DOKUMENTASI]`. **Bukan**
  pentest eksternal, bukan pengujian dari perangkat nyata.
- **Basis:** [SECURITY.md](../SECURITY.md) (jaminan), [AGENTS.md](../AGENTS.md)
  (aturan wajib), [DECISION_LOG.md](DECISION_LOG.md) (D-014, D-015, D-017,
  D-023, D-025), [LIMITATIONS.md](LIMITATIONS.md).
- Pohon yang diaudit: `main` `1c808c1` (tag `gate-f6`) + perbaikan F-03 pada
  PR F7 ini.

## Ringkasan

- Dari **6 jaminan** tabel SECURITY.md: **5 LULUS** terverifikasi, **1 tidak
  sesuai tulisan** (baris `SecureStore` — dipenuhi dengan mekanisme berbeda:
  tanpa penyimpanan sama sekali; lihat F-01).
- **7 temuan**: 0 kritis/tinggi; 1 sudah dipulihkan (F-02), 1 sudah
  diperbaiki di PR ini (F-03), 5 terbuka/tertunda (F-01, F-04…F-07) dengan
  rekomendasi.
- Tidak ada kerentanan yang dieksploitasi atau data yang bocor diketahui
  selama F0–F6 `[TERVERIFIKASI-KODE]` (tinjauan statis + pemindaian CI).

## Verifikasi jaminan (tabel SECURITY.md)

| # | Jaminan | Hasil | Bukti |
| --- | --- | --- | --- |
| 1 | Akses RAMA hanya baca (`GET`/`HEAD`) + satu `POST` login | **LULUS** — uji `allowlist_readonly_hanya_get_head` dan `allowlist_loginonly_post_hanya_path_login` menegakkan allowlist metode; POST hanya diizinkan ke `/cgi/users/login` dan hanya dengan `MethodPolicy::LoginOnly`. Pada kenyataannya aplikasi **tidak melakukan POST sama sekali**: login F6 = GET ber-header Basic (D-015); tidak ada pemanggil `Method::POST` di luar kebijakan dan uji `[TERVERIFIKASI-KODE]` `core/rama-http/src/client.rs` | `[HASIL-CI]` job `rust / fmt + clippy + test` pada run [49082704438](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49082704438) (uji workspace lulus) |
| 2 | Tanpa WebView | **LULUS (APK debug)** — nol pemakaian `WebView`/`loadUrl`/`OkHttp`/`Retrofit` di kode UI `[TERVERIFIKASI-KODE]`; pemindaian APK menemukan kelas `Landroid/webkit/WebView` hanya dirujuk `LinkifyCompat` (androidx.core, pengecualian D-013) pada kedua ABI | `[HASIL-CI]` artefak `apk-verify` run [49082704438](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49082704438) — LULUS; `scripts/ci/apk_verify.py` |
| 3 | Lalu lintas hanya HTTPS | **LULUS** — `network_security_config.xml` `cleartextTrafficPermitted="false"` pada `base-config`; tujuan unduh dibatasi `https://rama.unimal.ac.id/` (D-023, uji `host_luar_ditolak_tanpa_jaringan` menolak host lain tanpa menyentuh jaringan) | `[TERVERIFIKASI-KODE]` `xml/network_security_config.xml`, `core/rama-ffi/src/lib.rs` |
| 4 | `allowBackup="false"` | **LULUS** — atribut pada `AndroidManifest.xml` | `[TERVERIFIKASI-KODE]` `app/src/main/AndroidManifest.xml` |
| 5 | Tanpa telemetri/iklan | **LULUS** — dependensi runtime aplikasi hanya AndroidX, Kotlin/coroutines, JNA, UniFFI `[TERVERIFIKASI-KODE]` `android/*/build.gradle.kts`; pohon dependensi Rust (20 paket: krate `rama-*`, reqwest, scraper, url, serde_json, thiserror, uniffi, regex) tanpa paket analitik/crash-reporter `[HASIL-CI]` artefak `rust-dependency-tree` run [49082704438](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49082704438); nol endpoint jaringan selain RAMA di kode `[TERVERIFIKASI-KODE]` | seperti kolom Bukti |
| 6 | Cookie sesi dan kredensial disimpan terenkripsi (`SecureStore`) | **TIDAK SESUAI TULISAN** — kelas `SecureStore`/Android Keystore **tidak ada** di kode. Kenyataan lebih kuat untuk kredensial: **tidak ada penyimpanan sama sekali** — nol `SharedPreferences`/`DataStore`/berkas di kode aplikasi `[TERVERIFIKASI-KODE]`; klien login dibuat baru per panggilan dan dibuang sesudahnya (D-025); klien global tidak pernah menerima kredensial. Namun formulir kata sandi F6 tidak persisten dan tidak ada lapisan terenkripsi bila kelak diperlukan → **F-01** | `[TERVERIFIKASI-KODE]` grep `SharedPreferences|DataStore|FileOutputStream` (nol), `core/rama-ffi/src/lib.rs` (`klien_login`) |

## Kontrol di luar tabel SECURITY.md

Semua dari AGENTS.md/D-keputusan, diverifikasi kecuali dinyatakan lain:

1. **Kredensial tidak pernah ditulis.** `Fetched`/`LoginOutcome` tidak
   mencetak badan atau kredensial (`Debug` hanya panjang); uji login memakai
   sandi palsu `"u:p"`; secret uji hanya di environment `rama-inspect`
   (owner-only) `[TERVERIFIKASI-KODE]` `core/rama-http/src/client.rs`,
   `core/rama-auth/src/lib.rs`. Pemindaian PII berjalan pada laporan
   inspeksi (`scripts/leak-scan/pii_scan.py` di kedua workflow inspeksi)
   `[HASIL-CI]`.
2. **Isi terautentikasi tidak dicetak** — laporan/dashboard hanya struktur
   (penanda + tautan navigasi label/href; D-015, D-018, D-025)
   `[TERVERIFIKASI-KODE]` `core/rama-account/src/lib.rs`.
3. **Laju & anti-crawling** — `min_interval` 1100 ms, anggaran 60
   permintaan/klien, maks. 2 konkurensi, backoff 429/503 dengan
   `Retry-After`, redirect maks. 10 `[TERVERIFIKASI-KODE]`
   `core/rama-http/src/client.rs` + uji `config_default_mematuhi_aturan_jaringan`.
   `robots.txt` dibypass **hanya** atas perintah pemilik (D-014) dengan
   batas laju tetap; inspeksi 1 permintaan/detik `[DARI-DOKUMENTASI]`.
4. **CI & rantai pasokan** — semua Action pihak ketiga di-pin SHA penuh
   (checkout `3d3c42e5`, rust-cache `d1527c8f`, upload-artifact `cf430e03`,
   download-artifact `9000827c`, cargo-deny `bb119f76`, setup-java
   `d1374f8a`, setup-android `be39fa83`, setup-gradle `8da46b53`)
   `[TERVERIFIKASI-KODE]` `.github/workflows/ci.yml`; izin default
   `contents: read` (elevasi `contents: write` hanya job report untuk git
   notes); `persist-credentials: false` pada checkout; **tanpa**
   `pull_request_target`; workflow inspeksi hanya `workflow_dispatch` +
   environment `rama-inspect` (tak pernah dari fork/PR) `[TERVERIFIKASI-KODE]`
   `.github/workflows/*.yml`.
5. **Rantai pasokan dependensi** — `cargo deny` + `cargo audit` hijau
   `[HASIL-CI]` job `rust / supply-chain` run
   [49082704438](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49082704438);
   Gradle dependency verification aktif dengan `verification-metadata.xml`
   398 komponen (termasuk kotlin/compose 2.5.0 hasil regenerasi F6 — insiden
   F-02) `[HASIL-CI]` artefak notes run sama; Dependabot terkonfigurasi
   (`.github/dependabot.yml`) `[TERVERIFIKASI-KODE]`.
6. **Pemindaian APK** — pola terlarang: kunci privat, token GitHub, kunci
   AWS, kelas WebView (+ penelusuran pemerujuk dex); penjajaran 16 KB,
   `apksigner verify`, ABI tunggal per APK `[TERVERIFIKASI-KODE]`
   `scripts/ci/apk_verify.py`; hasil LULUS pada kedua ABI
   `[HASIL-CI]` `apk-verify.md` run
   [49082704438](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49082704438)
   (arm64-v8a 17,94 MB; armeabi-v7a 16,17 MB — debug, diukur saja).
7. **Aturan kode** — Rust: `unsafe_code = "forbid"`; Clippy
   `unwrap/expect/panic/todo/unimplemented/dbg` = `deny` (workspace lints)
   `[TERVERIFIKASI-KODE]` `Cargo.toml`; Kotlin: tanpa `runBlocking`,
   tanpa `!!` setelah perbaikan F-03 `[TERVERIFIKASI-KODE]` grep pada
   `android/app/src/main/kotlin`.
8. **Tanpa biner / data pribadi di repo** — nol berkas `*.apk/*.so/*.jks/*.b64`
   ter-track `[TERVERIFIKASI-KODE]` `git ls-files`; kanal outbox CI
   melewati redaksi sebelum di-push sebagai git notes
   `[DARI-DOKUMENTASI]` `scripts/ci/outbox_push.sh`.

## Temuan

| ID | Keparahan | Temuan | Status |
| --- | --- | --- | --- |
| F-01 | Info | Baris "Cookie sesi dan kredensial disimpan terenkripsi — `SecureStore` dengan Android Keystore" di SECURITY.md tidak sesuai implementasi (kelas itu tidak ada); realitas = tanpa penyimpanan sama sekali. Kalimat penutup SECURITY.md ("dokumen itu belum ada") juga kini basi | **Terbuka** — rekomendasi: pemilik menyesuaikan kata baris itu & kalimat penutup; audit tidak mengubah kebijakan sendiri |
| F-02 | Sedang | Dependabot #2 (kotlin 2.5.0) di-merge saat `main` merah — checksum 2.5.0 tak ada di `verification-metadata.xml` (run [49074177642](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49074177642) gagal) | **Dipulihkan** — regenerasi lewat mekanisme CI bawaan + PR #32 (`51a8e7a`); rekomendasi proses: merge hanya bila CI hijau |
| F-03 | Rendah | Satu `!!` di `BrowseRoute.kt` (`entryLabel!!`) — pelanggaran harfiah aturan "tanpa `!!`" meski terjaga cabang `when` | **Diperbaiki di PR F7 ini** (salinan `val entry` + smart-cast) |
| F-04 | Rendah | Dump classpath Gradle (`:app:dependencies`) tidak tersimpan sebagai artefak (jalur `mkdir` vs pola unggah keliru) — tercatat LIMITATIONS no. 7; versi digantikan bukti `verification-metadata.xml` | **Terbuka** — usul perbaikan jalur di F8 |
| F-05 | Info | Login end-to-end dengan kredensial nyata ke RAMA belum pernah dijalankan dari CI (uji F6 memakai server lokal in-process) | **Tertunda** — LIMITATIONS no. 28; ranah pemilik/perangkat |
| F-06 | Info | Aturan R8 `consumer-rules.pro` dan kebersihan WebView pada APK **release** masih `[HIPOTESIS]` (pengecualian `LinkifyCompat` hilang setelah R8) | **Tertunda** — F8 |
| F-07 | Rendah | `APK_SCAN_FORBIDDEN` (pemindaian varian kredensial mentah/base64/URL ke APK) belum dipasang di workflow — kemampuan ada di `apk_verify.py`, env kosong | **Terbuka** — usul: setel dari secret di job `apk / verifikasi` (F8) |

## Bukti utama

- **Run & SHA:** `gate-f6` `1c808c1`; run pascamerge F6
  [49082704438](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49082704438)
  (5/5 job hijau — sumber utama artefak audit: `apk-verify.md`,
  `rust-dependency-tree`, `verification-metadata.xml`, log lint/uji).
- **Artefak CI:** `apk-verify`, `gradle-verification-metadata`,
  `rust-dependency-tree`, `android-test-results` — dapat dibaca lewat
  outbox git notes `refs/notes/ci-out/<run_id>`.
- **Uji kunci:** `allowlist_*` (rama-http), `host_luar_ditolak`
  (rama-ffi), `login_kirim_header_basic_persis` (rama-auth),
  3 uji `login_dashboard_to` (rama-ffi), 4 uji `LoginModelTest`.

## Batasan audit

- Tinjauan statis + bukti CI saja: tanpa fuzzing, tanpa pengujian manual
  dari perangkat, tanpa audit dependensi transen manual per paket (mengandalkan
  `cargo deny`/`audit` + Gradle verification).
- Pengaturan repo tingkat server (secret scanning, branch ruleset, token
  owner) tidak dapat dibaca dari agen — mengandalkan
  [REPO_SETUP.md](REPO_SETUP.md) `[DARI-DOKUMENTASI]`.
- Token GitHub pemilik kedaluwarsa 2026-12-12 (LIMITATIONS no. 12) —
  keberlanjutan sesi tergantung sambung ulang di Arena.
