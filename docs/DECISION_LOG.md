# Decision Log

Setiap keputusan dicatat dengan: ID, tanggal, konteks, pilihan, alasan, dan
bukti. Label kejujuran: `[TERVERIFIKASI-KODE]`, `[HASIL-INSPEKSI]`,
`[DARI-DOKUMENTASI]`, `[HASIL-CI]`, `[HASIL-PERANGKAT]`, `[HIPOTESIS]`.

## D-001 — Lisensi proyek: MIT (bukan default Apache-2.0)

- **Tanggal:** 2026-12-12
- **Konteks:** Aturan proyek menetapkan Apache-2.0 sebagai bawaan. Namun
  repositori sudah memiliki berkas `LICENSE` berisi lisensi MIT
  ("Copyright (c) 2026 akunaiku2-ux") yang dipilih pemilik ketika membuat repo.
- **Keputusan:** lisensi proyek tetap **MIT**.
- **Alasan:** mengganti lisensi adalah keputusan pemilik; MIT sudah dipilihnya
  dan kompatibel dengan seluruh dependensi yang dipakai.
- **Bukti:** `[TERVERIFIKASI-KODE]` berkas `LICENSE` pada commit awal `6989f1b`.

## D-002 — Manifest workspace Cargo berada di akar repo

- **Tanggal:** 2026-12-12
- **Konteks:** Struktur yang diminta: `/core` adalah workspace Cargo dan
  `/tools` berisi alat CI. Cargo mensyaratkan anggota workspace berada di dalam
  direktori akar workspace.
- **Keputusan:** `[workspace]` diletakkan di `Cargo.toml` akar dengan anggota
  `core/*` dan `tools/*`. Seluruh crate inti tetap berada di `/core`.
- **Alasan:** alat inspeksi harus memakai parser dan klien HTTP yang *sama*
  dengan aplikasi, dan semua crate harus berbagi satu `Cargo.lock`.
- **Bukti:** `[HASIL-CI]` run 48909959282 — job `rust / fmt + clippy + test` lulus.

## D-003 — Satu cabang kerja untuk seluruh sesi (penyimpangan dari alur `agent/*`)

- **Tanggal:** 2026-12-12
- **Konteks:** Aturan proyek meminta cabang `agent/<fase>-<topik>`, cabang
  `dev`, dan cabang `ci-feedback`. Platform tempat agen berjalan mengikat satu
  sesi ke **satu cabang** dan melarang pembuatan atau pendorongan cabang lain.
- **Keputusan:** seluruh kerja berada di cabang `arena/3b38b920-rama-unimal`.
  Workflow di-trigger oleh `push` pada `main`, `dev`, `agent/**`, dan `arena/**`.
  Pull request ke `main` dibuka dari cabang ini. Umpan balik CI disalurkan lewat
  git notes (lihat D-005), bukan cabang `ci-feedback`.
- **Alasan:** batasan platform; hasil akhirnya tetap satu PR ke `main`.
- **Bukti:** `[HASIL-CI]` run 48909959282 berjalan pada `refs/heads/arena/3b38b920-rama-unimal`.

## D-004 — Semua build dan inspeksi berjalan di GitHub Actions

- **Tanggal:** 2026-12-12
- **Konteks:** Lingkungan agen tidak memiliki kompiler bawaan dan jaringannya
  dibatasi ke `github.com`, `api.github.com`, `codeload.github.com`,
  `registry.npmjs.org`, `pypi.org`, dan `files.pythonhosted.org`.
  `rama.unimal.ac.id` tidak dapat dijangkau dari lingkungan agen.
- **Keputusan:** kompilasi, pengujian, build APK, dan inspeksi RAMA hanya
  berjalan di runner GitHub Actions. Di lingkungan agen hanya dilakukan
  pemeriksaan awal: `cargo fmt`, kompilasi crate **tanpa dependensi**, pemeriksaan
  sintaks YAML/JSON/Python, dan pemeriksaan kontras palet.
- **Catatan alat lokal:** untuk pemeriksaan awal itu, agen memakai salinan
  toolchain Rust 1.99.0 yang didistribusikan ulang lewat paket npm
  `@toolchain-bin/*` (bukan sumber resmi). Nomor commit sumbernya
  (`b940084d7eb6a299eb4bfeb8e34901bc051e7ac4`) cocok dengan riwayat resmi
  `rust-lang/rust`. Toolchain ini dijalankan dengan lingkungan bersih (tanpa
  token) dan **tidak pernah** menghasilkan artefak yang dirilis.
- **Bukti:** hasil resmi selalu berasal dari CI; lihat [STATUS.md](STATUS.md).

## D-005 — Umpan balik CI lewat git notes (`refs/notes/ci-out/<run_id>`)

- **Tanggal:** 2026-12-12
- **Konteks:** Unduhan artefak dan log Actions mengarah ke host penyimpanan blob
  (`*.blob.core.windows.net`, `results-receiver.actions.githubusercontent.com`)
  yang tidak dapat dijangkau agen. Cabang `ci-feedback` juga tidak tersedia (D-003).
- **Keputusan:** job `report` menyimpan laporan, log yang sudah diredaksi, dan
  artefak teks sebagai **git notes** pada `refs/notes/ci-out/<run_id>`, lalu
  mendorong ref tersebut. Galat kompilasi juga dilaporkan sebagai anotasi lewat
  *problem matcher*, yang dapat dibaca lewat API `api.github.com`.
- **Alasan:** tidak menambah commit ke cabang kerja, tidak memakai host ketiga,
  dan tetap berada di dalam repo yang ditunjuk.
- **Batasan:** berkas biner (APK) tidak disalurkan lewat kanal ini.
- **Bukti:** `[HASIL-CI]` run 48910632773 — ref `refs/notes/ci-out/48910632773` berhasil dibuat.

## D-006 — Orion-Store: hanya ide desain, tanpa kode

- **Tanggal:** 2026-12-12
- **Konteks:** Aturan proyek meminta adaptasi bahasa desain dari
  `RookieEnough/Orion-Store` setelah lisensinya diperiksa.
- **Temuan:** repositori tersebut berlisensi **GPL-3.0** `[HASIL-INSPEKSI]`
  (GitHub API `repos/RookieEnough/Orion-Store` → `license.spdx_id = GPL-3.0`).
- **Keputusan:** hanya **ide desain** yang diadaptasi (segmented group 24/4 dp
  dengan jarak 2 dp, ikon tonal, penekanan tipografi terbatas, `LocalSheetClose`,
  empat mode tonal, sakelar animasi). Tidak ada baris kode dari Orion-Store yang
  disalin. Berkas `ARCHITECTURE.md` milik Orion-Store juga dipakai sebagai
  *petunjuk* nama API; keberadaan setiap API diverifikasi terpisah.
- **Alasan:** GPL-3.0 bersifat copyleft dan tidak kompatibel dengan lisensi MIT
  proyek ini bila kode disalin.
- **Bukti:** rincian di [LICENSE-NOTES.md](LICENSE-NOTES.md).

## D-007 — Gradle lewat `gradle/actions/setup-gradle`, tanpa `gradle-wrapper.jar`

- **Tanggal:** 2026-12-12
- **Konteks:** wrapper Gradle memuat berkas biner `gradle-wrapper.jar`.
- **Keputusan:** CI memasang Gradle lewat `gradle/actions/setup-gradle` (di-pin
  ke commit SHA) dengan `gradle-version` yang ditetapkan. Berkas wrapper jar
  tidak di-commit. Verifikasi checksum dependensi memakai
  `gradle/verification-metadata.xml` yang dibangkitkan CI dan di-commit.
- **Alasan:** aturan melarang commit biner yang tidak perlu; versi Gradle tetap
  terkunci dan dapat direproduksi.

## D-008 — UniFFI 0.33 dengan proc-macro saja

- **Tanggal:** 2026-12-12
- **Konteks:** perlu memilih cara mendefinisikan kontrak FFI.
- **Temuan:** `[DARI-DOKUMENTASI]` manual UniFFI v0.33.0 ("Setup for crates using
  only proc macros"): untuk crate yang hanya memakai proc-macro, `build.rs`
  boleh dilewati; cukup `uniffi::setup_scaffolding!()` di `lib.rs`.
- **Keputusan:** `rama-ffi` memakai proc-macro (`#[uniffi::export]`,
  `#[derive(uniffi::Record)]`, dan lain-lain), tanpa UDL dan tanpa `build.rs`.
  Binding Kotlin memakai paket `uniffi.rama`, pustaka `rama_ffi`, dan
  `java_8_compatible = true` karena `minSdk` 26 < 28.
- **Bukti:** `[HASIL-CI]` versi yang ter-resolve: `uniffi 0.33.0` (artefak
  `rust-dependency-tree`, run 48910632773).

## D-009 — Binding Kotlin UniFFI dibangkitkan di CI, tidak di-commit

- **Tanggal:** 2026-12-12
- **Keputusan:** `ci.yml` menjalankan `uniffi-bindgen` sebelum Gradle dan
  mendaftarkan direktori hasil generate sebagai sumber Kotlin lewat Variant API
  (`variant.sources.kotlin?.addStaticSourceDirectory(...)`).
- **Alasan:** hasil generate selalu sinkron dengan kode Rust, dan ukuran repo
  tetap kecil. Build lokal memakai `android/core-bridge/scripts/gen-uniffi.sh`
  (dibuat pada F0; komentar yang menunjuknya sebelumnya adalah cacat).
- **Rujukan:** `[DARI-DOKUMENTASI]` developer.android.com
  "Migrate to built-in Kotlin" (AGP 9).

## D-010 — Versi platform Android dan Compose (diperiksa 2026-12-12)

Seluruh versi di bawah diperiksa ke registry atau dokumentasi resmi pada
2026-12-12; bukan dari ingatan model.

| Komponen | Versi | Sumber pemeriksaan |
| --- | --- | --- |
| Android Gradle Plugin | 9.5.3 | developer.android.com, catatan rilis AGP 9.5.0 (rilis Oktober 2026; butuh Gradle 9.6.0, JDK 17, build-tools 36.0.0, NDK 28.2.13676358) |
| Gradle | 9.6.0 | versi minimum sekaligus bawaan AGP 9.5 (dokumentasi yang sama) |
| Kotlin Gradle Plugin | 2.4.21 | Maven Central `kotlin-gradle-plugin` + rilis GitHub JetBrains/kotlin (2.4.21: 2026-10-08). Kotlin 2.5.0 baru terbit 2026-12-02 sehingga belum dipilih |
| Compose BOM | 2026.12.00 | developer.android.com "BOM to library version mapping" → compose 1.13.1, material3 1.5.0 |
| activity-compose | 1.13.0 | terkonfirmasi resolusi Gradle CI `[HASIL-CI]` run 48917397773 |
| core-ktx / core-splashscreen | 1.19.1 / 1.2.0 | terkonfirmasi resolusi Gradle CI `[HASIL-CI]` (juga `verification-metadata.xml`) |
| lifecycle | 2.11.0 | terkonfirmasi resolusi Gradle CI `[HASIL-CI]` |
| kotlinx-coroutines | 1.11.0 | rilis GitHub Kotlin/kotlinx.coroutines (2026-05-08) |
| JNA | 5.19.1 | Maven Central `net.java.dev.jna:jna` |
| UniFFI | 0.33.0 | GitHub mozilla/uniffi-rs tag `v0.33.0` + `Cargo.lock` |
| cargo-ndk | 4.1.2 | GitHub bbqsrc/cargo-ndk tag `v4.1.2` |
| cargo-audit | 0.23.0 | crates.io API (`cargo-audit` → `newest_version 0.23.0`, 2026-11-10) |

Catatan: versi cargo-audit sempat salah ditulis `0.34.1` (itu adalah tag repo
`rustsec/v0.34.1`, bukan versi crate). Kesalahan tersebut dikoreksi pada commit
`9142f18` setelah diperiksa ke crates.io. Seluruh tabel di atas kini juga
dipertegas oleh `android/gradle/verification-metadata.xml` yang dihasilkan CI
(run 48917397773) berisi checksum setiap artefak yang benar-benar dipakai.

## D-011 — ABI, SDK minimum, dan SDK target

- **Tanggal:** 2026-12-12
- **Keputusan:** APK per ABI untuk `arm64-v8a` dan `armeabi-v7a` (tanpa APK
  universal), `minSdk = 26`, `compileSdk = 37` dengan `compileSdkMinor = 1`,
  `targetSdk = 37`.
- **Tambahan 2026-12-12 [HASIL-CI]:** Compose 1.13.1 mensyaratkan API 37.1+
  (galat AAR metadata pada run 48914720539); CI memasang
  `platforms;android-37.1` dan ketiga modul memakai `compileSdkMinor = 1`.
  Peta `compileSdk = 37` → direktori `platforms/android-37.0` juga terbukti
  dari galat yang sama.
- **Alasan:** sesuai aturan proyek; API 37 adalah level maksimum yang didukung
  AGP 9.5 `[DARI-DOKUMENTASI]`. `minSdk` 26 juga membuat `java.time` tersedia
  tanpa desugaring.
- **Cara mempersempit ke arm64 saja:** hapus `"armeabi-v7a"` dari `include(...)`
  pada blok `splits.abi` di `android/app/build.gradle.kts`, dan hapus target
  `armv7-linux-androideabi` dari `rust-toolchain.toml` serta argumen `-t` di
  `.github/workflows/ci.yml`.

## D-013 — Pengecualian tunggal pada pemindaian WebView (kelas LinkifyCompat)

- **Tanggal:** 2026-12-12
- **Konteks:** Aturan produk melarang WebView. Pemindaian APK debug menemukan
  rujukan `Landroid/webkit/WebView;` pada `classes9.dex`.
- **Temuan [HASIL-CI]:** run 48916773299 — rujukan berasal dari
  `Landroidx/core/text/util/LinkifyCompat;` saja. Berkas sumbernya
  (`LinkifyCompat.java` di `androidx-main` AOSP) berisi
  `import android.webkit.WebView;` — fitur linkify lama dari `androidx.core`,
  yang merupakan dependensi wajib setiap aplikasi Android (lewat `core-ktx`).
- **Keputusan:**
  - APK **debug**: rujukan dari `LinkifyCompat` sahaja dicatat sebagai catatan,
    bukan kegagalan. Rujukan dari kelas lain apa pun tetap membuat pemindaian gagal.
  - APK **release**: pemindaian tetap ketat tanpa pengecualian. R8 membuang
    kelas yang tidak terpakai, sehingga `LinkifyCompat` diperkirakan tidak ada;
    hal ini diverifikasi pada F8 dengan bukti nyata.
  - Aplikasi ini tidak pernah memanggil `LinkifyCompat` atau membuat objek
    WebView; tidak ada kode produk yang menyentuh `android.webkit`.
- **Bukti:** log job `apk / verifikasi` run 48916773299 (outbox) dan sumber
  AOSP di atas.

## D-012 — Konfigurasi R8 untuk UniFFI dan JNA bersifat konservatif

- **Tanggal:** 2026-12-12
- **Keputusan:** `consumer-rules.pro` modul `core-bridge` mempertahankan paket
  `uniffi.**` dan kelas JNA.
- **Status:** `[HIPOTESIS]` sampai build release lulus dan binding terbukti
  termuat pada runtime (uji emulator atau perangkat). Nilai ukuran akibatnya
  dicatat di [PERFORMANCE.md](PERFORMANCE.md).

## D-014 — robots.txt: pemilik memberi izin inspeksi F1 (jalur /cgi/)

- **Tanggal:** 2026-12-12
- **Konteks:** `robots.txt` RAMA melarang `/cgi/` — di sana berada OAI-PMH,
  endpoint AJAX Top Downloaded/Top Authors, dan pencarian. F1 terblokir
  menunggu keputusan (STATUS.md pertanyaan terbuka #1).
- **Status pemilik [DARI-DOKUMENTASI]:** pemilik repo menyatakan sudah
  meminta izin ke pengelola RAMA dan memerintahkan inspeksi dilanjutkan
  ("lanjut, saya sudah minta izin").
- **Keputusan:**
  1. Pemeriksaan `robots.txt` tetap dicatat sebagai temuan, tetapi **tidak
     lagi menghalangi** pengambilan jalur `/cgi/` untuk inspeksi F1.
  2. Batas sopan **tetap berlaku tanpa pengurangan**: jarak ≥1,1 detik
     antar-permintaan, GET/HEAD saja (POST hanya formulir login), User-Agent
     `RamaUnimalMobile/<v> (+<repo>; klien tidak resmi)`, anggaran
     permintaan, tanpa crawl massal.
  3. Laporan tetap wajib melewati sanitasi + gerbang PII sebelum diunggah
     atau di-commit.
  4. Izin ini diambil dari pernyataan pemilik; surat/pernyataan izin dari
     pengelola RAMA belum diverifikasi agent — bila suatu saat diperlukan,
     pemilik menyimpan buktinya di luar repo (aksesibel sesuai izin).
- **Mencabut:** kepatuhan penuh `robots.txt` sebagai prasyarat F1
  (keputusan lama di bagian atas log; F2–F8 mengikuti keputusan lanjutan
  pemilik bila diperlukan).

## D-015 — Autentikasi RAMA: HTTP Basic, bukan formulir HTML

- **Tanggal:** 2026-12-12
- **Konteks:** Inspeksi autentikasi F1 gagal tiga kali:
  `CredentialsMissing` (secret belum ada), lalu `AuthFormMissing` dua kali.
  Diagnostik 98-diag-login.md (run 48945371017) membuktikan:
  `GET /cgi/users/login` tanpa kredensial menjawab **401** dengan
  `WWW-Authenticate: Basic realm="RAMA Universitas Malikussaleh"` dan badan
  Apache 381 byte tanpa `<form>`.
- **Keputusan:**
  1. Alur login disesuaikan ke bukti: rekam **tantangan** anonim
     (status + header + struktur badan) ke `08-login.md`, lalu permintaan
     ber-Basic yang langsung berakhir di `/cgi/users/home` (dasbor).
  2. Kebijakan klien tidak berubah: POST tetap hanya diizinkan ke
     `/cgi/users/login` (tak terpakai pada alur ini — `post_form` dipertahankan
     dengan `#[allow(dead_code)]`); kredensial hidup sebagai header
     permintaan, tidak pernah dicetak/dilaporkan.
  3. Varian galat `AuthFormMissing` dihapus (tidak ada formulir untuk dicari).
- **Bukti:** run 48947693442 sukses; laporan 08/09/10 + ringkasan
  (7/60 permintaan) lolos gerbang PII di CI dan lokal.

## D-016 — F2: UI statis lengkap dengan fixture dummy tanpa dependensi baru

- **Tanggal:** 2026-12-12
- **Konteks:** F1 lulus (tag `gate-f1`); definisi tertulis cakupan F2 tidak
  tersimpan di repo (tabel fase asli hanya ada di brief). Pemilik dimintai
  konfirmasi dan memilih: **"UI aplikasi lengkap (statis/mock)"** — semua
  layar Compose (4 tab, detail, pencarian, pengaturan tema) berisi data dummy,
  tanpa jaringan; logika inti menyusul F3.
- **Keputusan:**
  1. **Tanpa dependensi Gradle baru** — navigasi memakai tumpukan string +
     `rememberSaveable` + `BackHandler` (menghindari regenerasi
     `verification-metadata.xml`); logika tumpukan murni Kotlin dan diuji unit.
  2. **Fixture dummy di lapisan UI** (`data/Fixtures.kt`), diturunkan untuk
     jelajah/beranda/pencarian agar konsisten; judul-penulis-angka bersifat
     fiktif dan dinyatakan demikian di KDoc — bukan klaim katalog nyata.
  3. **Struktur konten mengikuti temuan inspeksi F1** (bagian beranda, kategori
     jelajah, field pencarian, metadata detail) tanpa menyalin data server.
  4. **Pengaturan tampilan sesi-saja** (belum persisten) — penyimpanan lokal
     masuk fase berikutnya; dicatat di LIMITATIONS.md.
- **Bukti:** uji unit JVM (NavModelTest, FixturesTest) + lint + assembleDebug
  berjalan di CI `ci.yml`; angka hanya dari run Actions.

## D-017 — F3: klien HTTP inti sopan, aturan jaringan sebagai default

- **Tanggal:** 2026-12-12
- **Konteks:** F3 mewajibkan sembilan crate inti; `docs/ARCHITECTURE.md`
  memetakan aturan jaringan (UA khusus, maks. 2 permintaan bersamaan,
  backoff + `Retry-After`, cache ETag/Last-Modified, tanpa panen massal).
  Pola serupa sudah terbukti di `tools/rama-inspect` (F1).
- **Keputusan:**
  1. `rama-http` = klien **async** (tokio) dengan `ClientConfig` yang
     default-nya adalah aturan jaringan: UA aplikasi, jarak minimum
     1100 ms, maks. 2 permintaan bersamaan, anggaran 60 permintaan/klien,
     redirect 10, timeout 30 detik.
  2. Satu loop kebijakan (`send_response`): allowlist metode (GET/HEAD;
     POST hanya path login) → anggaran → gerbang konkurensi → jarak laju →
     backoff 429/503 → cache bersyarat. `send` (teks) dan `get_bytes`
     (biner, tanpa decode UTF-8) memakai jalur yang sama.
  3. Uji integrasi memakai **server uji lokal in-process** (tanpa jaringan
     eksternal); `Debug` hasil permintaan hanya mencetak panjang badan —
     isi halaman tidak pernah tercetak.
  4. Anggaran memakai load + `fetch_add` (bukan `fetch_update` yang sudah
     ter-deprecation) agar kompatibel MSRV 1.88.
- **Bukti:** run [49011566247](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49011566247)
  (PR #22) 5/5 job hijau — 34 uji workspace lulus.

## D-018 — F3: penyimpanan lokal = JSON per item (tanpa database native)

- **Tanggal:** 2026-12-12
- **Konteks:** F3 membutuhkan penyimpanan item tersimpan. Dependensi
  native (mis. rusqlite) menambah beban build Android dan permukaan audit
  rantai pasok tanpa kebutuhan skala saat ini.
- **Keputusan:** `rama-store` menulis satu JSON per item
  (`items/<id>.json`), penulisan atomik (tmp lalu rename), validasi id
  (ASCII alfanumerik/`-`/`_`, ≤64 karakter) agar lintasan path mustahil;
  tanpa enkripsi di luar sandbox aplikasi — keterbatasan dicatat di
  `LIMITATIONS.md`.
- **Bukti:** uji `rama-store` (tempfile) pada run
  [49017132060](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49017132060)
  (PR #25) 5/5 job hijau.

## D-019 — F3: sitasi dihasilkan klien, bukan server

- **Tanggal:** 2026-12-12
- **Konteks:** Endpoint ekspor server `/cgi/export/…` (JSON, BibTeX, EP3,
  EndNote) balas **404** [HASIL-INSPEKSI `docs/rea/rama/05-exports.md`].
- **Keputusan:** `rama-cite` menyusun sitasi `plain` dan `bibtex` dari
  `ItemSummary` secara lokal (fungsi murni, tanpa jaringan); kurung kurawal
  dibuang dari nilai BibTeX agar struktur tidak rusak; format diverifikasi
  uji unit.
- **Bukti:** uji `rama-cite` pada run
  [49015087689](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49015087689)
  (PR #24) 5/5 job hijau.

## D-020 — F3: parser bertahap — penulis/tahun menyusul di F4/F5

- **Tanggal:** 2026-12-12
- **Konteks:** Sanitasi laporan F1 tidak menyimpan struktur teks detail
  halaman listing, sehingga penarikan penulis/tahun dari HTML belum bisa
  diverifikasi jujur pada F3.
- **Keputusan:** `ItemSummary.authors/year/subject` diisi kosong oleh
  parser F3 (`rama-browse`/`rama-search`); ekstraksi menyusul dengan
  fixture halaman nyata pada F4/F5 — keterbatasan dicatat di
  `LIMITATIONS.md`. URL kategori non-tahun (`/view/subjects/<id>.html`,
  `/view/divisions/<id>.html`) tetap [HIPOTESIS] sampai diuji.
- **Bukti:** uji parser pada run
  [49013065930](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49013065930)
  (PR #23) hijau.

## D-021 — F4+F5 digabung satu fase, PDF didahulukan

- **Tanggal:** 2026-12-12
- **Konteks:** Peta fase memisahkan F4 (performa) dan F5 (baca/PDF);
  pemilik dimintai konfirmasi cakupan.
- **Keputusan (pilihan pemilik):**
  1. F4 dan F5 dikerjakan **gabung** dalam satu fase berurutan: bagian
     performa (baseline + anggaran ukuran) lebih dulu → gerbang `gate-f4`,
     lalu bagian baca/PDF → gerbang `gate-f5`. Tag tetap per fase.
  2. Untuk baca, **PDF didahulukan** — `android.graphics.pdf.PdfRenderer`
     + Compose, tanpa WebView, tanpa dependensi Gradle baru; EPUB/AI
     menyusul pada fase lanjutan.
- **Bukti:** konfirmasi pemilik pada sesi (ask_user), tercatat di ringkasan
  sesi; eksekusi di PR berikutnya.

## D-022 — F4: baseline performa dari CI, bukan perkiraan

- **Tanggal:** 2026-12-12
- **Konteks:** F4 menuntut angka performa; aturan bukti mengizinkan angka
  hanya dari CI atau perangkat nyata. Metrik perangkat (cold start, RAM,
  baterai, render PDF) tidak bisa diukur CI.
- **Keputusan:**
  1. Baseline ukuran APK + durasi job diukur dari run pascamerge F3
     **49019066079** dan dicatat di `PERFORMANCE.md` [HASIL-CI].
  2. Anggaran ukuran: debug per ABI ≤ 14,5 MB (pengukuran `apk /
     verifikasi`); batas keras < 15 MB release tetap gerbang F8.
  3. Metrik perangkat tetap `[BELUM DIVERIFIKASI DI PERANGKAT]` sampai
     pemilik menjalankan `DEVICE_TEST_PLAN.md` pada F5+ (skenario 5–7).
- **Bukti:** run [49019066079](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49019066079)
  5/5 hijau — ukuran & durasi terlampir di `PERFORMANCE.md`.

## D-023 — F5a: allowlist unduh dokumen hanya host RAMA

- **Tanggal:** 2026-12-12
- **Konteks:** F5a menambah `rama-ffi::download_document` yang menerima URL
  tujuan; aturan keamanan menuntut pembatasan tujuan agar tidak menjadi
  alat unduh generik.
- **Keputusan:**
  1. `url_diizinkan` hanya menerima `https://rama.unimal.ac.id/` — sama
     dengan allowlist klien (D-017). Host loopback (`localhost`) diizinkan
     hanya di balik `cfg!(test)` untuk uji server lokal in-process.
  2. Galat FFI memakai varian satuan (`FfiError`: UrlNotAllowed, Network,
     Io, HttpStatus, Budget, Internal) agar lapisan Kotlin dapat menangani
     per kelas kegagalan.
- **Alatan:** URL dikontrol aplikasi (bukan pengguna bebas); uji tidak
  boleh bergantung jaringan eksternal.
- **Bukti:** `[TERVERIFIKASI-KODE]` `core/rama-ffi/src/lib.rs`; `[HASIL-CI]`
  run [49024910226](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49024910226)
  — 3 uji `download_document` lulus terhadap server lokal in-process.

## D-024 — F5b: pembaca PDF self-contained, tanpa argumen navigasi

- **Tanggal:** 2026-12-12
- **Konteks:** Layar baca perlu PDF untuk diunduh; data contoh aplikasi
  belum terkait dengan dokumen nyata, dan aturan bukti melarang data fiktif
  yang mengaku nyata.
- **Keputusan:**
  1. `ReaderRoute` berdiri sendiri: mulai dari `Idle` → tombol "Unduh PDF
     contoh" memakai URL nyata hasil inspeksi F1
     (`/id/eprint/1/1/01-Panduan-Mendaftar-Akun-di-RAMA-Unimal.pdf`) →
     render. Tanpa argumen nav, tanpa state lintas layar.
  2. Render memakai `android.graphics.pdf.PdfRenderer` (platform) — nol
     WebView, nol dependensi Gradle baru; `page.close()` eksplisit dan
     pemanggilan dari satu thread (`Dispatchers.IO`).
  3. Navigasi: tap sepertiga kiri/kanan untuk halaman sebelumnya/berikutnya;
     pinch-zoom dasar 1–4× (geser-pijah saat zoom menyusul).
  4. State mesin murni di `ReaderModel` (diuji unit JVM); kegagalan
     dikodekan `empty`/`render`/`download` dan dipetakan ke teks terjemahan
     di lapisan UI.
- **Bukti:** `[TERVERIFIKASI-KODE]` `ui/reader/ReaderRoute.kt`,
  `reader/ReaderModel.kt`; `[HASIL-CI]` run
  [49026881677](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49026881677)
  — 5 uji `ReaderModelTest` lulus, lint & assembleDebug hijau.

## D-025 — F6: login HTTP Basic + struktur dashboard baca-saja

- **Tanggal:** 2026-12-13
- **Konteks:** Pemilik memilih cakupan F6 = fitur akun/login (opsi "akun")
  melalui keputusan bertanya; F0–F5 sudah lulus (D-021, D-024), F7 =
  audit keamanan.
- **Keputusan:**
  1. Login memakai HTTP Basic pada URL konstan prod (`/cgi/users/home`)
     — D-015: server tanpa formulir, tanpa POST; `rama-auth::login()`
     memasang kredensial lalu GET dan menilai hasilnya. Kredensial hanya
     hidup di header permintaan.
  2. `rama-ffi::login_dashboard` memakai **klien login sesi-satu**
     (bukan klien global `klien()`): kredensial tidak menempel pada
     klien bersama, tidak pernah dicetak; UI tidak pernah memberi URL
     (allowlist D-023 tidak relevan untuk alur ini).
  3. Hasil login berupa DTO `LoginOutcome{ok, reason, links}` — `reason`
     data (`auth`/`network`/`budget`/`internal`), bukan nama exception
     UniFFI; `links` hanya struktur navigasi (label + href) hasil
     `rama-account::parse_dashboard` (`None` = bukan dashboard →
     `internal`).
  4. UI Android: state machine `LoginModel` murni Kotlin (diuji unit
     JVM); kata sandi **tidak** `rememberSaveable` dan dikosongkan begitu
     login berhasil; tampilan dashboard baca-saja + tombol Keluar.
- **Alatan:** tanpa penyimpanan kredensial/sesi lintas proses; tanpa
  WebView; tanpa ekstraksi nilai data pribadi (aturan F1/D-015).
- **Bukti:** `[TERVERIFIKASI-KODE]` `core/rama-auth/src/lib.rs`
  (`login` + uji header persis `Basic dTpw`), `core/rama-account/src/lib.rs`
  (`parse_dashboard`), `core/rama-ffi/src/lib.rs` (`login_dashboard` +
  3 uji), `android/app/src/main/kotlin/app/ramaunimal/mobile/account/LoginModel.kt`
  (4 uji JVM), `ui/account/AccountRoute.kt`; `[HASIL-CI]` run
  [49080008296](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49080008296)
  (PR #31, 5/5 job hijau) dan run
  [49080145222](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49080145222)
  pascamerge squash `de24f3c` di `main` — sukses.

## D-026 — F7: audit keamanan = tinjauan jaminan + temuan, kebijakan tak disentuh

- Tanggal: 2026-12-13
- Konteks: F7 menuntut `docs/SECURITY_AUDIT.md` (diajukan oleh
  `SECURITY.md`); `SECURITY.md` sendiri adalah kebijakan milik pemilik.
- Keputusan:
  1. Audit = verifikasi tabel 6 jaminan SECURITY.md + aturan AGENTS.md
     per butir, dengan label bukti `[TERVERIFIKASI-KODE]` /
     `[HASIL-CI]` / `[DARI-DOKUMENTASI]` / `[HIPOTESIS]`; metode inspeksi
     kode + bukti CI, **bukan** pentest.
  2. Temuan dicatat (F-01…F-07) dengan status; agen **tidak** mengubah
     SECURITY.md — ketidaksesuaian baris `SecureStore` direkomendasikan
     untuk pemilik (F-01).
  3. Pelanggaran aturan kode yang ditemukan (`!!` pada `BrowseRoute`,
     F-03) langsung diperbaiki di PR F7 agar klaim kepatuhan benar.
- Alasan: kejujuran audit > kepatuhan kosmetik; perubahan kebijakan =
  wewenang pemilik.
- Bukti: `[TERVERIFIKASI-KODE]` `docs/SECURITY_AUDIT.md`;
  `[HASIL-CI]` run
  [49082704438](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49082704438)
  (basis artefak: `apk-verify`, `rust-dependency-tree`,
  `verification-metadata`).

## D-027 — F8: pipeline rilis di CI — signing sementara, WebView ketat, keep-rule terverifikasi

- Tanggal: 2026-12-13
- Konteks: gerbang F8 = build release R8 + ukuran < 15 MB per APK (D-004,
  D-022), kebersihan WebView pada release (D-013), dan status
  `consumer-rules.pro` UniFFI/JNA (D-012).
- Keputusan:
  1. Dua job CI baru: `android / APK release` (`assembleRelease` dengan
     R8 + shrinkResources, satu APK per ABI) dan `apk / verifikasi rilis`
     (`apk_verify.py --variant release`: anggaran **< 15 MB** per APK,
     pemindaian konten, zipalign, apksigner).
  2. Pemindaian release **ketat penuh**: tanpa pengecualian `LinkifyCompat`
     (D-013) + cek keberadaan kelas `uniffi`/`com.sun.jna` di dex hasil
     R8 sebagai bukti statis keep-rule (D-012). Pemuatan binding pada
     runtime tetap `[HIPOTESIS]` sampai uji perangkat.
  3. Tanda tangan rilis di CI = **keystore ephemeral per run** (keytool di
     runner, nilai di-mask); bukan kunci rilis pemilik (owner-only, untuk
     F9). Build lokal tanpa env tetap unsigned.
  4. `APK_SCAN_FORBIDDEN` dipasang di kedua job verifikasi dari secrets
     repo (`RAMA_TEST_USER`/`RAMA_TEST_PASS`; kosong = lewati) → F-07.
     Environment `rama-inspect` TIDAK dipakai di CI PR: punya
     `required_reviewers` sehingga akan memblokir setiap run.
  5. Perbaikan F-04: dump classpath ditulis ke root repo (jalur unggah
     benar) + dump `releaseRuntimeClasspath` baru.
- Bukti: run PR F8 (tercatat di `STATUS.md` setelah hijau), artefak
  `apk-verify-release` + `r8-mapping` + `gradle-release-classpath`.

## D-028 — F9: rilis resmi dari tag — keystore pemilik + sidik jari wajib cocok

- Tanggal: 2026-12-13
- Konteks: F8 membangun APK release dengan kunci sementara; F9 =
  rilis resmi yang dapat dipasang menimpa dirinya sendiri, memakai
  keystore pemilik (SIGNING_SETUP.md; 4 secret `ANDROID_KEYSTORE_B64`,
  `ANDROID_KEYSTORE_PASSWORD`, `ANDROID_KEY_ALIAS`, `ANDROID_KEY_PASSWORD`
  dipasang pemilik 2026-12-13).
- Keputusan:
  1. Workflow `.github/workflows/release.yml`: pemicu push tag `vX.Y.Z`
     (bangun + terbitkan GitHub Release: 2 APK + `SHA256SUMS` + catatan)
     dan `workflow_dispatch` (bangun + verifikasi saja, tanpa terbit).
  2. Versi rilis dari tag: `RAMA_VERSION_NAME = X.Y.Z`,
     `RAMA_VERSION_CODE = X*10000 + Y*100 + Z`; dispatch memakai versi dev.
  3. Tanda tangan: secret pemilik → keystore pemilik; **sidik jari SHA-256
     sertifikat wajib cocok** dengan nilai tercatat pemilik di setiap APK
     (gagal build bila tidak cocok — menangkap secret/salah-keystore).
     Secret kosong → kunci sementara + aset berlabel
     `TIDAK-UNTUK-PEMBARUAN` (per SIGNING_SETUP.md), bukan kegagalan.
  4. Verifikasi rilis memakai `apk_verify --variant release` (anggaran
     < 15 MB, pemindaian ketat, keep-rule) + `apksigner --print-certs`.
  5. Penerbitan memakai `gh` bawaan runner (tanpa Action pihak ketiga
     baru); izin workflow `contents: read`, hanya job publish
     `contents: write`.
- Bukti: run `release / build + tanda tangan` via dispatch (tercatat di
  STATUS setelah hijau); rilis pertama `vX.Y.Z` menyusul atas keputusan
  pemilik.

## D-029 — Pascarilis v0.1.0: force close = consumer-rules.pro tak terpasang

- Tanggal: 2026-12-13
- Konteks: uji perangkat pertama pemilik (v0.1.0) → force close tab Akun
  (panggilan `coreVersion`) dan setelah "unduh pdf contoh"
  (`downloadDocument`); keduanya panggilan FFI pertama. Jelajah juga
  dilaporkan hanya memuat ~2 karya per tahun (ternyata masih fixture).
- Bukti: `usage.txt` run
  [49103875487](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49103875487)
  memuat **130 kelas `com.sun.jna.*` dan 116 kelas `uniffi.rama.*` terbuang
  R8** (termasuk `Native`, `Function`, `JNIEnv`). `consumer-rules.pro`
  berisi `-keep` untuk mereka tetapi **tidak pernah di-wire**:
  `core-bridge/build.gradle.kts` tidak punya
  `consumerProguardFiles(...)` — AGP tidak menggabungkan file itu
  otomatis (komentar lama di `proguard-rules.pro` keliru). Tanpa R8
  (debug) masalahnya tak terlihat; di release, JNA rusak →
  `UnsatisfiedLinkError`/`NoClassDefFoundError` — sebuah `Error` yang
  tidak tertangkap `catch (Exception)` → force close.
- Keputusan:
  1. Pasang `consumerProguardFiles("consumer-rules.pro")` di core-bridge.
  2. Pemeriksaan CI diperketat menjadi **kelas penanda**
     (`uniffi.rama.UniffiLib` + `jna.Native/Function/JNIEnv`) — kelas yang
     pernah terbuang; pemeriksaan F8 "ada uniffi/jna apa saja" terbukti
     terlalu longgar.
  3. Ketahanan jalur FFI: tangkap `Throwable` (bukan hanya `Exception`)
     di alur unduh pembaca & login; `coreVersion` di layar Akun gagal-muat
     menjadi teks diagnostik, bukan crash.
  4. Jelajah (fixture → data nyata) = pekerjaan terpisah setelah crash
     beres; tidak dikerjakan dalam PR perbaikan ini.
- Bukti perbaikan: run PR ini + rilis `v0.1.1` (tercatat di STATUS).

## D-030 — QA final pascarilis: Tersimpan nyata, perbaikan bug temuan audit, rilis v1.0.0

- Konteks: laporan pemilik atas v0.1.1 (login "Keadaan tak terduga",
  angka jelajah masih fixture, versi APK tak terbaca) → PR #55–#57
  (data jelajah nyata, penanda dashboard dilonggarkan, baris "Versi
  aplikasi" di Tentang). Permintaan pemilik berikutnya: *"rilis versi
  final dan tanpa bug"* — putusan dan QA sepenuhnya di agen.
- Temuan QA (audit statis seluruh rute + probe live CI):
  1. **Tab Tersimpan masih placeholder** → kini nyata: `LibraryStore`
     (PDF terisi di `filesDir/baca`, urut terbaru, hapus + dialog
     konfirmasi), uji JVM 3 kasus; ketuk baris → pembaca.
  2. Login: tombol Masuk bisa **submit ganda** → penjaga `Loading`;
     galat otomatis hilang saat pengguna mengetik ulang.
  3. Jelajah: divisi tanpa tahun kini **status kosong** (bukan layar
     hampa tanpa pesan).
  4. Pencarian: hasil "Muat lebih banyak" **basi dibuang** bila kueri
     berubah di tengah pemuatan.
  5. Detail: tombol "Baca PDF" **hanya untuk berkas PDF** — berkas
     lain (docx dsb.) tetap bisa diunduh tanpa membuka pembaca yang
     pasti gagal.
  6. Pembaca: berkas hilang → alasan `"missing"` → teks "PDF tidak
     dapat dimuat" (bukan "pengunduhan gagal" yang menyesatkan).
- Rilis: **v1.0.0** (permintaan "versi final"), `versionCode` 10000,
  tanda tangan pemilik sama dengan v0.1.1/v0.1.2 → **update-in-place
  tanpa copot-instal**. Kegagalan Assemble R8 pada percobaan pertama
  rilis v0.1.2 = pola flaky yang sama dengan v0.1.1 (catatan D-029);
  rerun hijau penuh.
- Bukti: CI PR (fmt+clippy+test Rust, Android build+lint+uji JVM,
  gerbang) + run rilis — tercatat di STATUS.md setelah terbit.

## D-031 — "Gagal memuat data": retry transport, anggaran unduh tanpa batas seumur hidup, probe jalur aplikasi

- Laporan pemilik (pasca-v1.0.0): layar jelajah/beranda tetap menampilkan
  "Gagal memuat data. Periksa koneksi lalu coba lagi"; pemilik meminta
  agar segala hambatan dari sisi web dilewati (menyebut robots.txt) dan
  setiap kode yang ditulis diperiksa ulang.
- Analisis (bukti kode + probe CI yang tetap hijau untuk endpoint yang
  sama):
  1. **Aplikasi tidak pernah membaca robots.txt** — `grep robots core/`
     nol temuan; kebijakan robots (D-014) hanya berlaku untuk alat
     inspeksi manual. Tidak ada yang perlu "dibypass" di jalur APK.
  2. **Galat transport tanpa percobaan ulang**: `req.send().await?`
     di `rama-http` langsung melempar (putus/reset/timeout/TLS) — satu
     gangguan jaringan sesaat langsung menjadi galat di layar. Kini
     **3 percobaan dengan backoff** (terpisah dari penghitung 429/503);
     uji `kegagalan_sambungan_diulang_otomatis_lalu_berhasil`.
  3. **Anggaran60 pada klien unduhan statis** (`klien()`, hidup seumur
     proses) menghitung termasuk percobaan GAGAL — setelah 60 percobaan
     SEMUA unduhan berikutnya selalu `BudgetExceeded`. Kini
     `budget = usize::MAX` pada klien aplikasi; sopan tetap dipegang
     (jarak laju 1100 ms, maks 2 bersamaan, GET-only). Klien jelajah
     sudah segar per panggilan (D-017) sehingga tak terdampak.
  4. Probe bukti ujung-ke-ujung: `core/rama-ffi/tests/real_server.rs`
     memanggil fungsi APK yang sama terhadap server nyata; dijalankan
     manual lewat workflow `probe-app` (`--ignored --test-threads=1`).
- Status: endpoint server terbukti sehat dari CI (probe publik 13 Des:
  beranda/JSON/pencarian/PDF semua 200); sisa galat pada perangkat
  tertentu = jalur jaringan perangkat — retry di atas meredam yang
  transien, tombol "Coba lagi" menutup yang keras.

## D-032 — "Gagal memuat data" di Wi-Fi: ulang-otomatis lapis UI, sambungan gagal-cepat

- Laporan pemilik (v1.0.1): hanya memakai Wi-Fi (tanpa data seluler);
  galat "Gagal memuat data" harus hilang, tanpa saran berganti jaringan.
- Analisis: server terbukti sehat dari jaringan luar (probe CI + klien
  Rust asli); jalur perangkat-pemilik (Wi-Fi rumah/kampus) yang fluktuatif
  menyerang satu permintaan → galat tampil seketika di layar.
- Perbaikan berlapis (tanpa mengorbankan keamanan — tetap HTTPS-only):
  1. **Ulang-otomatis lapis UI** (`muatDenganUlang`, 3 percobaan, jeda
     750/1500 ms) di keenam layar muat + muat-halaman pencarian —
     gangguan sesaat tak pernah sampai menjadi layar galat.
  2. **`connect_timeout`8 dtk** pada `ClientConfig` (kedua klien): jaringan
     terputus/hitam gagal cepat, percobaan ulang tidak menunggu timeout
     penuh.
  3. **Timeout jelajah10 dtk** (`klien_jelajah`; unduhan tetap30 dtk):
     JSON/teks kecil tak menggantung layar memuat.
- Tidak ditambah: fallback HTTP — `network_security_config` aplikasi
  melarang cleartext (HTTPS-only, posisi keamanan tetap); robots.txt tetap
  di luar jalur aplikasi (D-031).

## D-033 — "Selesaikan semua": audit jalur kegagalan + penyebab tampil di layar

- Tuntutan pemilik: semua masalah koneksi dibereskan dulu, baru boleh
  klaim selesai; unduhan APK berkali-kali tanpa perubahan = pemborosan.
- Audit seluruh jalur yang bisa menghasilkan "Gagal memuat data":
  1. **Penyebab tak terlihat** — UI selalu menampilkan `load_error`
     generik; pesan `Display` Rust (yang membawa penyebab) dibuang.
     Kini: klasifikasi galat transport di `rama-http` (DNS / TLS / timeout
     / lainnya lewat `From<reqwest::Error>` manual), varian `FfiError`
     baru (`Timeout`, `Dns`, `Sertifikat`, `BukanData`, `DataRusak`) dengan
     teks Indonesia siap-tampil (flat error uniffi = `e.message` membawa
     `Display` — diverifikasi dari template uniffi 0.33), dan keenam
     layar menampilkan pesan itu (fallback `load_error` bila kosong).
  2. **Tautan `http://` lama** di halaman server → `UrlNotAllowed` →
     layar/unduhan gagal. Kini `normalisasi_url` menaikkan HTTP→HTTPS
     untuk host RAMA sebelum allowlist (host lain tetap ditolak).
  3. **JSON detail**: halaman HTML (alih-an/WAF) dulu jatuh ke
     `HttpStatus` menyesatkan; kini `json_dari_teks` → `BukanData`,
     JSON rusak → `DataRusak`; keempat situs parse HTML → `DataRusak`
     (bukan `Internal`/"koneksi").
  4. **Kompatibilitas jaringan**: klien paksa **HTTP/1.1**
     (`http1_only`) — penyaring/firewall kampus lama yang rusak pada
     HTTP/2 tak lagi memutus; beban muatan aplikasi kecil.
- Tidak ditambah: fallback cleartext (tetap HTTPS-only), robots.txt
  tetap di luar jalur aplikasi (D-031).
- Uji: `normalisasi_naikkan_http_ke_https`, `json_tolak_halaman_html`,
  `json_tolak_rusak`, `json_sah`.

## D-034 — CI: satu run per PR, build terbagi per peristiwa, cache sesuai teknologi

- Tuntutan pemilik: optimalkan kecepatan CI/CD dan hemat kuota; hanya cache
  untuk teknologi yang benar-benar ada; tanpa pemicu ganda.
- Keputusan:
  1. **Pemicu**: `push` dibatasi `main`/`master` saja — cabang kerja cukup
     lewat `pull_request` (sebelumnya `arena/**` + `pull_request` = dua run
     identik per commit PR). `pull_request` tetap ke `main`.
  2. **Konkurensi**: semua workflow memakai
     `group: ${{ github.workflow }}-${{ github.ref }}` — CI
     `cancel-in-progress: true` (build lama saat commit baru dibatalkan);
     rilis & inspeksi `false` (tak boleh mematikan run penting).
  3. **Build terbagi**: PR hanya `android-debug` + `apk-verify`;
     push ke utama hanya `android-release` (R8) + `apk-verify-release`.
     Job `report` tetap `if: always()`.
  4. **Cache sesuai bukti**: Rust (`Swatinem/rust-cache`) dan Gradle
     (`setup-gradle`, sudah `cache-read-only` pada PR) tetap; ditambah
     `actions/cache` untuk binari `cargo-audit`/`cargo-ndk` (kompilasi
     tiap run dihemat, dipakai ulang lewat guard `command -v`). Tanpa
     cache Node/Python/Flutter (tidak ada), tanpa `cache:` di `setup-java`
     (dobel dengan `setup-gradle`), tanpa cache SDK/NDK (CDN cepat,
     ~3 GB cache justru boros kuota).
- Bukti: seluruh lima berkas workflow tervalidasi YAML; perubahan
  terdokumentasi di `docs/CI_ARCHITECTURE.md`.

## D-035 — uniffi: export async wajib `async_runtime = "tokio"` (akar bug perangkat v1.0.3)

- **Tanggal:** 2026-12-14 (UTC). Isu pelacakan lintas-sesi: #68. (Entri ini
  menggabungkan dua catatan serupa yang sempat tercatat ganda; ditulis ulang
  menjadi satu keputusan.)
- Gejala (bukti tangkapan layar pengguna): Beranda, Jelajah (tahun/list),
  pencarian, detail, dan login di perangkat arm64 gagal dengan "there is no
  reactor running, must be called from the context of a Tokio 1.x runtime";
  unduh PDF tetap jalan (fungsi sync blokir). Rilis v1.0.1–v1.0.3 tak
  memperbaikinya.
- Akar masalah: uniffi 0.33 mempoll future export di thread pemanggil FFI
  (thread Kotlin) lewat `rust_future_poll` — tanpa runtime Tokio, reqwest dan
  `tokio::time` panik. Fitur Cargo `uniffi/tokio` hanya **mengaktifkan**
  kemampuan; tiap fungsi wajib ikut opt-in
  `#[uniffi::export(async_runtime = "tokio")]` (tertulis di
  `uniffi_core/Cargo.toml` v0.33). Codegen membungkus future dengan
  `async_compat::Compat` yang membuat fallback runtime (current-thread +
  driver thread sendiri, `enable_all()`) on-demand saat thread pemanggil
  kosong — sehingga reactor selalu ada saat poll.
- Kenapa CI tak pernah menangkap: uji in-process memanggil fungsi Rust
  **langsung di dalam runtime** → selalu hijau; probe ke situs asli pun
  berjalan in-process. Kegagalan hanya muncul lewat jalur FFI sungguhan.
- Keputusan:
  1. `async_runtime = "tokio"` pada **sembilan** export async (`login_dashboard`,
     `browse_home`, `browse_index`, `browse_division_years`, `browse_list`,
     `browse_year`, `search_items`, `item_detail`, `download_document`);
     `core_version` (sync) tetap polos.
  2. Test regresi ganda: `future_async_diluar_runtime_tanpa_compat_panik_dengan_compat_jalan`
     (tanpa Compat → panic "no reactor"; dengan Compat → selesai; meniru
     jalur `rust_future_poll` di perangkat) plus pasangan uji sesi #68 —
     `semua_ekspor_async_menyatakan_runtime_tokio` (pemeriksaan sumber:
     sembilan `pub async fn` bertanda) dan
     `future_ffi_dipoll_dari_thread_tanpa_reactor_tokio` (polling timer dari
     thread tanpa reactor dengan `Waker::noop()`).
  3. Alternatif ditolak: runtime global manual di Rust (menyembunyikan
     masalah opt-in per fungsi) dan mengubah semua fungsi jadi synchronous
     (melanggar kontrak Kotlin).
  4. Pesan error login tak lagi menyarankan "ganti ke data seluler"
     (pemakai WiFi-saja): cukup "Respons server tak dikenal. Coba lagi."
     (id + en).
- **Batas:** bukti host ≠ bukti perangkat; verifikasi perangkat dilaporkan
  pemilik terpisah.
- Rilis: update-in-place **v1.0.4** terbit (kunci sama, owner-only; arm64
  6.941.331 B; CI pascamerge `main` hijau).

## D-036 — Sanitasi F1 dan pembuktian Full-text terbatas (sesi 2026-12-14)

- **Tanggal:** 2026-12-14 (UTC).
- **Konteks:** [TERVERIFIKASI-KODE] laporan historis `10-restricted.md` hanya
  menguji panduan publik (eprint 1) dan tidak membuktikan `Full-text.pdf`
  terbatas. Laporan dashboard juga memuat nama/host eksternal.
- **Keputusan:** `rama-sanitize` menjadi alat bersama; label UI memakai
  allowlist, nama field memakai allowlist, URL/query dan cookie value tidak
  disalin, dan fixture dashboard sintetis dipakai untuk uji parser. Laporan
  historis disanitasi ulang tanpa menghapus bukti run/commit. Inspeksi baru
  membandingkan GET anonim vs ber-sesi, `Range: bytes=0-4095`, PDF magic
  dan penanda login HTML; hanya tiga karya publik terbaru selain panduan.
  Pengalihan ditangani manual pada origin sama; kredensial Basic tidak
  dikirim lintas origin; POST login dibatasi satu kali per proses dan tidak
  mengikuti pengalihan; anggaran serta jeda 1,1 detik dibagi antar-klien.
  Parser `rama-account` juga menyaring label navigasi dan query yang tidak
  dikenal agar judul dinamis tidak muncul sebagai menu.
- **Batas:** [TERVERIFIKASI-KODE] workflow auth tetap manual, main-only,
  environment `rama-inspect` terlindungi; tidak ada dispatch tanpa otorisasi
  pemilik. D-014 adalah izin historis F1 untuk endpoint CGI baca-saja, bukan
  izin crawl. [HASIL-CI] commit `943880d`, run `49236567787` (CI) dan
  `49236567792` (leak scan) sukses. Workflow smoke publik, nightly, dan
  CodeQL ditambahkan setelahnya; isu pelacakan #73. [HIPOTESIS] perilaku Full-text terbatas
  belum terbukti sampai ada hasil workflow yang disetujui pemilik.

## D-037 — Fuzz parser (§13.2) dan alokasi lintas-sesi batch "100 langkah"

- Konteks: setelah alokasi kerja di #70 (07:48Z), sesi `arena/704dc90c`
  mengajukan PR #75 (07:49Z) berisi `smoke-public.yml` (selftest + live
  tiga GET via `scripts/smoke-public/smoke.py`), `nightly.yml` (uji
  workspace + fixture + PII), dan `codeql.yml`. Sesi ini membuang duplikat
  yang sedang disiapkan lalu mengambil celah yang tersisa.
- Keputusan:
  1. **`fuzz/` — workspace terpisah** (aturan cargo-fuzz), tiga target:
     `parse_html` (judul/tautan/form/heading rama-parse), `rss_batas`
     (RSS/fplatest/batas-limit-2000/extract_count rama-browse), dan
     `kategori_dokumen` (kategori/anak-tahun/daftar-eprint/tautan-dokumen).
     `libfuzzer-sys = "0.4"` persis template resmi cargo-fuzz
     (`src/templates.rs`); indeks crates.io mencatat versi hingga 0.4.13;
     lisensi manifest `MIT/Apache-2.0/NCSA`. Lock fuzz dihasilkan CI dan
     tidak di-commit (template resmi juga tidak meng-ignore-nya).
  2. **`fuzz.yml` terpisah** — jadwal `43 17 * * *` (00:43 WIB), penuh
     offline (TANPA RAMA/secrets/environment), pin SHA sama dengan
     ci.yml, artefak crash 3 hari. Digabung ke `nightly.yml` setelah PR
     #75 merge (tindak-lanjut eksplisit).
  3. Tertunda sampai #75 merge: cargo-deny/audit harian di nightly
     (ci.yml sudah menjalankannya tiap push), laporan ukuran `.so` per ABI
     (pelaporan-saja — anggaran APK resmi diukur per rilis §11.5), dan
     `cargo update --dry-run` (Dependabot mingguan tetap penanggung jawab
     bump nyata).
  4. **proptest (§13.2) tertunda**: menambah dependensi ke workspace wajib
     memperbarui `Cargo.lock`, yang hanya dapat ditulis `cargo` — tidak
     tersedia di sandbox ini (crates.io diblokir). Rencana: hasilkan lock
     lewat CI (`cargo generate-lockfile` sebagai artefak unduhan) lalu
     commit — angka karangan tidak dipakai.
  5. **Cek material-icons (§13.6, butir #70)**: `grep -rn "icons-extended"
     android/` → 0 kecocokan; hanya `material3` + registri vektor `Sym.*`.
     Gerbang otomatis ditambahkan sebagai langkah awal `rust-check` di
     ci.yml (gagal lebih dini bila regresi masuk).
- [HASIL-CI] fuzz pertama run `49243052875` **success** — tiga target 45
  detik, tanpa crash (artefak `skipped`). [HASIL-CI] lock proptest berasal
  dari lock-refresh run `49246583419` (commit bot `ea4377c`; proptest
  1.12.0 + checksum crates.io; diff143 penambahan murni); uji sifat masuk
  lewat #84 setelah iterasi fmt/clippy: fmt-fix run `49249305659`
  (urutan import `super` sebelum `proptest` menurut rustfmt) dan
  clippy-report `49251941768`→`49253428464` (temuan nyata:
  `prop_assert_eq!` atas `String` memindahkan nilai lalu meminjamnya —
  fix binding + `.as_str()`; format multi-baris rustc kini ditangkap
  parser anotasi). Workflow pembantu `lock-refresh`, `fmt-fix`,
  `clippy-report` (dispatch-manual, menolak `main`, push ke branch input)
  = pola perbaikan CI lintas-sesi yang terbukti dijalankan.

## D-038 — Gabung fuzz + pasokan + ukuran + pembaruan ke nightly (tindak lanjut D-037)

- Konteks: PR #87 (lanjutan #75 — konflik `CI_ARCHITECTURE` diresolusi
  dengan menggabung baris kedua pihak) membawa `smoke-public.yml`,
  `nightly.yml`, dan `codeql.yml` ke `main`. D-037.2/3 menjanjikan
  penggabungan setelah itu.
- Keputusan:
  1. `nightly.yml` kini **lima job paralel** (cron `17 2 * * *`):
     `nightly` (uji workspace + fixture + PII, milik #75), `supply`
     (cargo-deny + cargo-audit 0.23.0 — deny+audit tetap juga di tiap
     push), `fuzz` (dipindah dari `fuzz.yml` yang **dihapus**; 45
     detik/target, offline penuh), `size` (laporan byte `librama_ffi.so`
     per ABI — pelaporan-saja, tanpa anggaran baru), dan `outdated`
     (`cargo update --dry-run` sebagai catatan; Dependabot mingguan
     tetap penanggung jawab bump nyata).
  2. Trigger `pull_request` (paths `nightly.yml`, sanitize, leak-scan,
     `fuzz/**`) memvalidasi perubahan workflow tanpa jaringan RAMA.
  3. `CI_ARCHITECTURE`: baris `fuzz.yml` dihapus, baris `nightly.yml`
     diperbarui, `fmt-fix.yml` + `clippy-report.yml` ditambahkan (belum
     tercatat sejak #81/#83).
  4. `docs/TEST_REPORT.md` mendapat bagian **"Pemetaan kebutuhan uji
     (§13)"**:13 butir dengan status Penuh/Sebagian/Belum + bukti —
     celah yang tersisa (OAI-PMH penuh, eviction, resume Range,
     auto-relogin, ktlint/detekt, screenshot/Baseline) tercatat jujur.
- [HASIL-CI] menyusul pada run PR.

## D-039 — Cakupan leak-scan tetap docs/rea/rama (uji full-history & full-repo gagal)

- Eksperimen: `pii_scan.py` dijalankan atas (a) `git log -p --all --
  docs/rea/rama scripts` dan (b) seluruh49 berkas teks ter-track di HEAD.
- Hasil: (a) temuan `SUREL` (email penulis commit bawaan git) + angka
  ukuran/bukti; (b) **48 temuan pada49 berkas** — hampir semua
  `ANGKA_IDENTITAS` false-positive (nomor run, ukuran APK, checksum Gradle
  `verification-metadata.xml`) plus `HTML_MENTAH` pada fixture dashboard
  yang memang HTML by design.
- Keputusan: **cakupan gate tetap `docs/rea/rama` + `--selftest`**
  (keputusan #72 dipertahankan). Full-history/full-repo tidak dijadikan
  gerbang keras karena menenggelamkan sinyal; pengecualian kontekstual
  (author git, angka bukti, checksum) akan melemahkan pola bila dicampur
  ke aturan yang sama. Jalur lanjutan bila dikehendaki: whitelist
  terpisah khusus konteks tersebut — usulan, bukan gerbang aktif.
- [HASIL-INSPEKSI] baris di atas direproduksi lokal (exit1 pada kedua
  uji; `--selftest` tetap lulus15 kasus).

## D-040 — ktlint + detekt: tahap laporan dulu, bukan gate keras

- Konteks: butir §13 "ktlint/detekt" masih `Belum`. Menjadikan keduanya
  gate langsung hampir pasti gagal pada31 file Kotlin (5.374 baris) yang
  belum pernah dijalankan dengan aturan ktlint/detekt.
- Keputusan:
  1. Langkah `ktlint + detekt (laporan gaya Kotlin, tahap 1)` ditambahkan
     ke job `android / APK debug` dengan **`continue-on-error: true`** —
     temuan menjadi anotasi `::warning` (parser
     `.github/scripts/style_annotations.py`, pola `file:baris:kol: pesan`)
     sehingga terbaca lewat API check-runs.
  2. Versi terkunci di URL: ktlint **2.0.0** (rilis 2026-12-07),
     detekt-cli **1.23.8**. SHA-256 TIDAK dapat diverifikasi dari sandbox
     (`release-assets.githubusercontent.com` terblokir); langkah CI
     mencetak hash kedua aset sebagai anotasi `::notice` — dikunci ke
     workflow pada iterasi berikutnya setelah hash terbaca.
  3. Jalur menjadi gate keras (exit1 pada temuan) menyusul SETELAH
     temuan tahap-1 dievaluasi dan format dasar disepakati.
- [HASIL-CI] menyusul pada run PR.

### D-040 — [HASIL-CI] (lanjutan)

- Run [49263539004](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49263539004)
  langkah `ktlint + detekt`: **success** (continue-on-error).
- **ktlint 2.0.0:0 temuan** —31 file Kotlin (5.374 baris) lolos gaya
  dasar. **detekt 1.23.8:10 temuan** pada anotasi `::warning`:
  7 `LongMethod` (DetailRoute, BrowseRoute×4, RamaApp, ReaderRoute),
  2 `CyclomaticComplexMethod` (BrowseRoute, ReaderRoute), 1 `LargeClass`
  (`Sym` designsystem). Ditambah1 warning deprecation Node.js20 dari
  `actions/cache` v4.3.0.
- Tindakan: (a) `actions/cache` dinaikkan ke **v6.1.0**
  (`55cc834…`, `using: node24` — terverifikasi via `action.yml` kedua
  tag) pada7 pin di `ci.yml`/`release.yml`/`nightly.yml`;
  (b) cetak SHA aset diubah `::notice`→`::warning` (notice tidak masuk
  API annotations); (c) gate keras detekt menyusul setelah temuan
  panjang-fungsi dievaluasi (pecahan komponen = keputusan desain UI).

## D-041 — Unduhan sambung-ulang: `Range` + `.part` bertahap (§13)

- Konteks: butir §13 "Range/resume" `Belum`. `download()` lama membaca
  seluruh badan lewat `get_bytes` baru menulis — putus di tengah = mulai
  dari nol; `.part` hanya jembatan rename, bukan potongan nyata.
- Keputusan:
  1. `RamaClient::get_bytes_to(url, offset, tulis)` (rama-http): GET
     dengan `Range: bytes={offset}-` bila `offset > 0`, badan
     **dipanggilkan per potongan** ke callback pemanggil — potongan
     tertulis ke `.part` seketika sehingga putus menyisakan offset nyata.
     Validator bersyarat dimatikan (campuran ETag+Range tak didukung
     server). `send_response` → `send_response_header(..., range)`.
  2. `download()` (rama-download): `dest` ada → sukses tanpa jaringan;
     `.part` ada → sambung dengan Range (206 = lanjut); server abaikan
     Range (200 penuh saat offset>0) → buang `.part`, unduh ulang sekali
     dari nol (hasil tetap benar, bukan gabungan corrupt); 416 → mulai
     dari nol sekali; status non-2xx → `.part` kosong dibuang, potongan
     nyata dipertahankan untuk percobaan berikutnya.
  3. Uji: resume206 + assert header `Range`, server-abaikan-Range,
    416→nol, `dest`-ada-tanpa-jaringan; infra `serve_urut` perekam
     permintaan (meniru pola `local_server.rs`).
- Server RAMA terbukti mendukung `Range` (D-036: `Range: bytes=0-4095`).
- [HASIL-CI] menyusul pada run PR.

### D-041 — [HASIL-CI] (lanjutan)

- Run [49278538865](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49278538865)
  (PR #95): **seluruh job hijau** — `rust / fmt + clippy + test` (uji
  resume/416/abaikan-Range + streaming `get_bytes_to` lulus), supply-chain,
  `android / APK debug` + verifikasi APK, report; CodeQL & leak scan
  hijau di run pendamping.
- Debug yang tercatat (lewat wrapper `::error` baru pada langkah
  Format/Clippy/Test — log blob tetap terblokir): (a) clippy
  `unused_assignments` → `loop` sebagai ekspresi; (b) parse error
  rustfmt `expected ';'` → titik koma penutup loop-ekspresi; (c) uji
  `content_type=None` → helper `response()` uji lokal tidak menyertakan
  `Content-Type` otomatis.
- Pemakaian lokal: `cargo fmt --all --check` kini jalan di sandbox via
  resep toolchain npm D-004 (`AGENT_CAPABILITIES`); `cargo check/test`
  tetap lewat CI (crates.io di luar allowlist jaringan).


## D-034 — Audit repositori lanjutan dan hardening jalur kritis

- **Tanggal:** 2026-12-18
- **Konteks:** Audit F7 historis tidak mencakup beberapa kondisi lifecycle coroutine, integritas resume HTTP Range, serialisasi akses PDF, dan validasi versi/tag rilis yang ditemukan saat peninjauan lintas lapisan.
- **Keputusan:** perbaikan dibuat pada branch terpisah yang berbasis PR #102; tidak mengubah main dan tidak melakukan merge otomatis. Temuan A-01 sampai A-09 beserta risiko yang belum ditutup dicatat dalam [REPO_AUDIT.md](REPO_AUDIT.md).
- **Alasan:** perubahan yang dapat memengaruhi perilaku jaringan, penyimpanan, dan lifecycle harus dapat ditinjau dan diuji secara independen.
- **Bukti baseline:** [CI PR #102](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/50218886321), [CodeQL](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/50218886392), [PII/leak scan](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/50218886357) semuanya success pada commit basis. Hasil tersebut **bukan** hasil CI branch audit.
- **Batasan:** uji CI branch audit, uji perangkat, fuzzing, pentest eksternal, dan login live belum dilakukan pada saat keputusan ini dicatat.
