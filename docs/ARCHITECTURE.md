# Arsitektur

Status dokumen ini mencerminkan **F9** (antarmuka lengkap + dua belas crate
Rust — termasuk harness uji `rama-ffi-path-test`; aturan jaringan diterapkan
di `rama-http`). Struktur target per fase ikut dinyatakan; yang belum ada
ditandai sebagai rencana.

## Prinsip

1. **Nol WebView** — seluruh UI Jetpack Compose; tidak ada lapisan web.
2. **Rust sebagai inti** — aturan bisnis, parsing, HTTP, penyimpanan, dan
   sitasi hidup di crate Rust; Kotlin hanya shell dan rendering.
3. **Satu sumber kebenaran versi** — `Cargo.lock` (Rust) dan
   `gradle/libs.versions.toml` (Android), keduanya di-pin; Dependabot menjaga.
4. **Bukti di atas klaim** — setiap pernyataan teknis berlabel; angka berasal
   dari CI atau perangkat, bukan perkiraan.

## Diagram lapisan

```text
┌──────────────────────────────────────────────────────────────┐
│ android/app — Jetpack Compose (Material 3 Expressive)        │
│   4 tab: Beranda · Jelajah · Tersimpan · Akun                │
├──────────────────────────────────────────────────────────────┤
│ android/core-designsystem — tema (Light/Dark/Dusk/OLED/You), │
│   tipografi, ikon Sym.* (Material Symbols, digenerate)       │
├──────────────────────────────────────────────────────────────┤
│ android/core-bridge — RamaCore (pintu Kotlin), binding       │
│   UniFFI hasil generate, librama_ffi.so per ABI, aturan R8   │
└──────────────────────────┬───────────────────────────────────┘
                           │ UniFFI (JNA)
┌──────────────────────────▼───────────────────────────────────┐
│ core/rama-ffi — permukaan FFI (proc-macro, setup_scaffolding)│
│ core/rama-types — DTO bersama, CORE_VERSION                  │
│ core/rama-http — klien sopan (aturan jaringan) · rama-parse  │
│ core/rama-browse · rama-search · rama-auth · rama-account    │
│ core/rama-cite · rama-store · rama-download — inti F3        │
│ core/rama-ffi-path-test — harness uji jalur FFI (CI)        │
└──────────────────────────────────────────────────────────────┘
```

## Alur build (CI)

```text
cargo fmt/clippy/test ─┐
cargo deny + audit ────┤ (paralel)
                       ▼
cargo ndk (arm64-v8a, armeabi-v7a) → librama_ffi.so
uniffi-bindgen → binding Kotlin (build/generated/uniffi/kotlin)
gradle assembleDebug + lint + test → APK per ABI
apk_verify.py → ABI/zipalign/apksigner/ukuran/pemindaian
report → ci-report.md + log + artefak → git notes (outbox)
```

Detail: [CI_ARCHITECTURE.md](CI_ARCHITECTURE.md).

## Keputusan kunci

| ID | Keputusan |
| --- | --- |
| D-001 | Lisensi MIT (bukan Apache-2.0) |
| D-002 | Workspace Cargo di akar repo |
| D-003 | Satu cabang kerja (penyimpangan `agent/*`, dibatasi platform) |
| D-004 | Semua build/inspeksi di GitHub Actions |
| D-005 | Umpan balik CI lewat git notes |
| D-006 | Orion-Store: ide desain saja (GPL-3.0), tanpa kode |
| D-007 | Gradle via action; wrapper jar tidak di-commit; verification-metadata di-commit |
| D-008 | UniFFI 0.33 proc-macro saja |
| D-009 | Binding Kotlin di-generate di CI |
| D-010 | Versi platform (AGP 9.5.3, Kotlin 2.4.21, Compose BOM 2026.12.00) |
| D-011 | ABI arm64-v8a + armeabi-v7a, minSdk 26, compileSdk 37 minor 1 |
| D-012 | Aturan R8 konservatif [HIPOTESIS] |
| D-013 | Pengecualian tunggal LinkifyCompat pada pemindaian WebView (debug) |
| D-017 | Klien HTTP inti sopan — aturan jaringan sebagai default `ClientConfig` |
| D-018 | Penyimpanan lokal = JSON per item, tanpa database native |
| D-019 | Sitasi dihasilkan klien (endpoint ekspor server = 404) |
| D-020 | Parser bertahap — penulis/tahun menyusul di F4/F5 |
| D-021 | F4+F5 digabung; PDF didahulukan (tanpa WebView) |
| D-022 | Baseline performa dari CI, bukan perkiraan |
| D-023 | Unduh dokumen hanya host RAMA (allowlist + galat satuan) |
| D-024 | Pembaca PDF self-contained dengan PDF contoh nyata |

Rincian dan alasan: [DECISION_LOG.md](DECISION_LOG.md).

## Gaya desain (adaptasi ide dari Orion-Store, tanpa kode GPL)

- Tile berikon utama, penekanan spring saat ditekan, reveal berjenjang,
  grup pengaturan bersegmen 24/4 dp dengan jarak 2 dp, ikon tonal,
  empat mode tonal (terang/gelap/senja/OLED + Material You).
- Aksen: teal, emerald, slate; tanpa gradien ungu/situs; tanpa emoji pada label.
- Bahasa antarmuka Indonesia; `values-en` untuk Inggris.

## Aturan jaringan (diterapkan — `rama-http`, D-017)

- User-Agent `RamaUnimalMobile/<versi> (+<URL repo>; klien tidak resmi)`.
- Maks. 2 permintaan bersamaan di aplikasi; 1/detik di CI; backoff
  eksponensial + jitter pada 429/503 menghormati `Retry-After`;
  cache bersyarat ETag/Last-Modified.
- Tanpa panen massal; pemanenan hanya atas tindakan pengguna, per halaman.

Default `ClientConfig` (uji unit di `rama-http`): jarak minimum 1100 ms,
maks. 2 permintaan bersamaan, anggaran 60 permintaan per klien, redirect 10,
timeout 30 detik; allowlist metode GET/HEAD (POST hanya path login).
Seluruh kebijakan terpusat di satu loop dan diuji terhadap server uji lokal
in-process — tanpa jaringan eksternal pada uji.

## Pembaca PDF (F5)

Alur ujung-ke-ujung tanpa WebView dan tanpa dependensi Gradle baru:

1. `DetailRoute` → tombol **Baca PDF** → `ScreenKey.READER` → `ReaderRoute`
   (tumpukan navigasi satu berkas, D-024).
2. Tombol "Unduh PDF contoh" memanggil `RamaCore.downloadDocument` (suspend,
   binding UniFFI async) → `rama-ffi::download_document` → `rama-download`
   lewat `RamaClient` global (aturan jaringan D-017; tujuan dibatasi
   allowlist host RAMA, D-023) → berkas di `filesDir/baca/`.
3. `PdfPageSource` membuka berkas dengan `PdfRenderer` (platform) dan
   merender halaman aktif ke Bitmap width-fit pada `Dispatchers.IO`;
   pageCount/render/close diserialisasi agar lifecycle penutupan tidak
   berjalan bersamaan dengan render (`page.close()` eksplisit).
4. `ReaderModel` (murni, diuji JVM) memegang state
   Idle/Loading/Ready/Failed; `ReaderRoute` memetakan state ke Compose:
   tap sepertiga kiri/kanan (prev/next), pinch-zoom 1–4×, indikator halaman
   bergaya tabular.

## Login akun (F6)

Alur ujung-ke-ujung tanpa WebView dan tanpa penyimpanan kredensial:

1. `AccountRoute` (tab Akun) → `RamaCore.loginDashboard` (core-bridge,
   suspend, binding UniFFI async) → `rama-ffi::login_dashboard` —
   klien login sesi-satu (kredensial hanya untuk satu panggilan),
   URL konstan prod `/cgi/users/home` (D-025).
2. `rama-auth::login` memasang HTTP Basic lalu GET (D-015 tanpa
   formulir) → `AuthOutcome` + badan hanya untuk status 2xx.
3. `rama-account::parse_dashboard` menilai penanda dashboard (Logout +
   Profile) → daftar tautan navigasi (label + href) baca-saja; 200 tanpa
   penanda → `reason = "internal"`.
4. `LoginOutcome` (DTO) → `LoginModel` (murni, diuji unit JVM:
   Idle/Loading/Success/Failed) → Compose: kata sandi bukan
   `rememberSaveable`, dikosongkan saat sukses; daftar dashboard +
   tombol Keluar. Kegagalan dipetakan `auth`/`network`/`budget`/
   `internal` ke teks terjemahan di lapisan UI.
