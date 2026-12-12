# Catatan Lisensi Pihak Ketiga

Terakhir diperbarui: 2026-12-12. Sumber lisensi: berkas LICENSE/SPDX masing-
masing proyek (diperiksa lewat GitHub API atau teks lisensi langsung).

## Komponen yang masuk APK / repo

| Komponen | Lisensi | Cara pemakaian |
| --- | --- | --- |
| Proyek ini | MIT | `LICENSE` |
| Material Symbols Rounded (google/material-design-icons) | Apache-2.0 | Hanya **hasil generate** `Symbols.kt`; SVG sumber tidak ikut di-commit. Atribusi di `NOTICE` |
| AndroidX (ui, material3, foundation, core, activity, lifecycle, splashscreen) | Apache-2.0 | Dependensi Gradle |
| Kotlin stdlib | Apache-2.0 | Dependensi |
| UniFFI (mozilla/uniffi-rs) | **MPL-2.0** | Binding FFI. MPL bersifat file-per-file: tidak ada kode MPL yang disalin ke berkas milik proyek ini; kewajiban notice di `NOTICE` |
| JNA (java-native-access/jna) | Apache-2.0 **atau** LGPL-2.1-or-later (dual) | Dipakai dengan **pilihan Apache-2.0** (tercantum di berkas LICENSE JNA: `SPDX-License-Identifier: Apache-2.0 OR LGPL-2.1-or-later`) |
| Ide desain Orion-Store (RookieEnough/Orion-Store) | GPL-3.0 | **Hanya ide desain** (D-006); tidak ada baris kode yang disalin — GPL tidak dipakai pada kode proyek ini |

## Komponen hanya-alat (tidak masuk APK)

| Komponen | Lisensi |
| --- | --- |
| Toolchain Rust & Cargo | Apache-2.0 OR MIT |
| Gradle, Android Gradle Plugin | Apache-2.0 |
| cargo-ndk, cargo-deny, cargo-audit, uniffi-bindgen CLI | Apache-2.0 / MIT sesuai crates masing-masing (lolos `cargo deny check`) |

## Verifikasi otomatis

`cargo deny check` (job `rust / supply-chain`) memeriksa lisensi seluruh pohon
dependensi Rust terhadap daftar izin di `deny.toml` (termasuk MPL-2.0 untuk
UniFFI) — [HASIL-CI] run 48917397773.
