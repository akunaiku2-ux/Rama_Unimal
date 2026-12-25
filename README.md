# RAMA UNIMAL

**Aplikasi Android tidak resmi** (unofficial) untuk repositori institusi
**RAMA Universitas Malikussaleh** — https://rama.unimal.ac.id/.

> **Pernyataan tidak resmi:** proyek ini bukan produk resmi Universitas
> Malikussaleh maupun pengelola RAMA. Tidak berafiliasi, tidak didukung, dan
> tidak mewakili institusi. Nama dan aset institusi tidak dipakai. Ada hubungan
> dan izin? Lihat `docs/OUTREACH.md`.

## Ringkasan

- **100% native, nol WebView** — UI Jetpack Compose (Material 3 Expressive),
  inti logika di Rust, jembatan UniFFI.
- **Baca-saja**: tidak ada setor/hapus/edit; hanya GET/HEAD kecuali formulir
  login bila fitur akun diaktifkan.
- **Sopan pada server**: User-Agent khusus, patuh `robots.txt`, rate-limit,
  backoff dengan jitter, tanpa panen massal.
- **Tanpa telemetri**, tanpa backend, tanpa HTTP cleartext.

## Status

Fase F0–F9 **LULUS** — termasuk rilis resmi
[v0.1.0 … v1.0.10](https://github.com/akunaiku2-ux/Rama_Unimal/releases)
(APK terbit tiap perbaikan, update-in-place). Sejak **v0.1.2** seluruh
layar memakai data nyata inti Rust (fixture hanya untuk uji JVM). Bukti
rinci di [docs/STATUS.md](docs/STATUS.md), celah yang masih terbuka di
[docs/LIMITATIONS.md](docs/LIMITATIONS.md), hasil inspeksi di
`docs/rea/rama/`.

## Struktur

```text
core/        workspace Rust: rama-types, rama-parse, rama-browse,
             rama-search, rama-http, rama-download, rama-cite,
             rama-store, rama-account, rama-auth, rama-ffi
             (+ harness uji jalur FFI rama-ffi-path-test)
android/     aplikasi Compose (app, core-bridge, core-designsystem)
tools/       rama-inspect, rama-sanitize, uniffi-bindgen
scripts/     generator ikon, pemeriksaan palet, util CI
docs/        STATUS, DECISION_LOG, ARCHITECTURE, LIMITATIONS, PERFORMANCE, …
```

## Membangun

Semua build resmi berjalan di GitHub Actions (`ci.yml`). Secara lokal:

```bash
# Inti Rust
cargo test --workspace

# APK debug (memerlukan Android SDK 37.1, NDK 28.2, JDK 17)
android/core-bridge/scripts/gen-uniffi.sh   # binding Kotlin
cd android && gradle :app:assembleDebug
```

Prasyarat terperinci: [docs/REPO_SETUP.md](docs/REPO_SETUP.md) (untuk pemilik)
dan [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Bukti dan label

Setiap klaim teknis berlabel `[TERVERIFIKASI-KODE]`, `[HASIL-INSPEKSI]`,
`[DARI-DOKUMENTASI]`, `[HASIL-CI]`, `[HASIL-PERANGKAT]`, atau `[HIPOTESIS]`.
"Selesai" berarti ada URL+ID run Actions, SHA, kesimpulan, dan artefak.
Angka hanya dari CI atau perangkat — lihat [docs/PERFORMANCE.md](docs/PERFORMANCE.md).

## Lisensi

MIT — lihat [LICENSE](LICENSE). Pihak ketiga: lihat [NOTICE](NOTICE) dan
[docs/LICENSE-NOTES.md](docs/LICENSE-NOTES.md). Ide desain diadaptasi dari
`RookieEnough/Orion-Store` (GPL-3.0) **tanpa menyalin kode**.
