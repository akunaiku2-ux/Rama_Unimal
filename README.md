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

Fase F0 (bootstrap + CI) dan F1 (inspeksi RAMA) **LULUS** — bukti di
[docs/STATUS.md](docs/STATUS.md), hasil inspeksi di `docs/rea/rama/`.
Fase F2: UI aplikasi lengkap (statis, data dummy) pada `android/app`.

## Struktur

```text
core/        crate Rust (rama-types, rama-ffi; rama-http dst. menyusul F3)
android/     aplikasi Compose (app, core-bridge, core-designsystem)
tools/       alat workspace (uniffi-bindgen; rama-inspect menyusul F1)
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
