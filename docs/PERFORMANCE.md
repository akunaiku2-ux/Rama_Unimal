# Performa

Angka di bawah berasal dari pengukuran nyata. Label wajib:
`[HASIL-CI]` (Actions), `[HASIL-PERANGKAT]` (perangkat pengguna), atau
`[BELUM DIVERIFIKASI DI PERANGKAT]`.

## Ukuran artefak — run 48917397773 [HASIL-CI]

| Berkas | Ukuran | SHA-256 (awal) |
| --- | --- | --- |
| `RAMA-UNIMAL-debug-6d02d04-app-arm64-v8a-debug.apk` | 13.847.275 byte (13,21 MB) | `29b5899f…` |
| `RAMA-UNIMAL-debug-6d02d04-app-armeabi-v7a-debug.apk` | 13.686.969 byte (13,05 MB) | `7ca19a9c…` |
| `librama_ffi.so` arm64-v8a (debug) | 355.640 byte | — |
| `librama_ffi.so` armeabi-v7a (debug) | 244.476 byte | — |

Catatan: ini build **debug** (tanpa R8). Batas < 15 MB per ABI dihitung untuk
APK **release** pada F8; angka release belum ada.

## Ukuran artefak — baseline F4, run 49019066079 (pascamerge F3) [HASIL-CI]

| Berkas | Ukuran | Delta vs F0 | SHA-256 (awal) |
| --- | --- | --- | --- |
| `RAMA-UNIMAL-debug-2208d78-app-arm64-v8a-debug.apk` | 14.038.228 byte (13,39 MB) | +190.953 byte | `5a0eae5d…` |
| `RAMA-UNIMAL-debug-2208d78-app-armeabi-v7a-debug.apk` | 13.877.922 byte (13,24 MB) | +190.953 byte | `2cf43e24…` |

Pertumbuhan ~0,18 MB per ABI dari F0 ke F3 = inti Rust 9 crate + DTO
(terverifikasi lewat `cargo tree` artefak `rust-dependency-tree`).

**Anggaran ukuran (F4):**

- Debug per ABI: **≤ 14,5 MB** — di atas baseline +0,5 MB; bila terlampaui,
  telusuri dependensi sebelum merge (pengukuran tetap di `apk / verifikasi`).
- Release per ABI: **< 15 MB** — gerbang keras di F8 (D-004 peta fase).

## Durasi CI — run 49019066079, cache hangat (pascamerge F3) [HASIL-CI]

| Job | Durasi |
| --- | --- |
| `rust / fmt + clippy + test` | 40 detik |
| `rust / supply-chain (deny + audit)` | 66 detik |
| `android / APK debug` | 1 menit 59 detik |
| `apk / verifikasi` | 33 detik |
| `report / ci-report + outbox` | 10 detik |
| **Total dinding** (19:55:28 → 19:58:59 UTC) | **3 menit 31 detik** |

## Durasi CI — run 48917397773, cache hangat [HASIL-CI]

| Job | Durasi |
| --- | --- |
| `rust / fmt + clippy + test` | 39 detik |
| `rust / supply-chain (deny + audit)` | 55 detik |
| `android / APK debug` | 2 menit 17 detik |
| `apk / verifikasi` | 21 detik |
| `report / ci-report + outbox` | 11 detik |
| **Total dinding** (02:09:21 → 02:12:56 UTC) | **3 menit 35 detik** |

Run pertama tanpa cache lebih lama; angka per-run tersedia di halaman run.

## Kepatuhan jaringan (target desain, diterapkan F3)

- Aplikasi: maks. 2 permintaan bersamaan; tanpa panen latar belakang.
- CI: maks. 1 permintaan/detik, konkurensi 1; hanya berpemicu manual
  untuk jalur terautentikasi.

## Perangkat

Semua metrik berikut **[BELUM DIVERIFIKASI DI PERANGKAT]** — diisi setelah
pengguna menginstal APK dan melaporkan hasil (skenario sudah tercantum di
[DEVICE_TEST_PLAN.md](DEVICE_TEST_PLAN.md) — skenario 5–7 mencakup sesi baca
dan render PDF pada F5):

- Waktu dingin → layar utama:
- Ukuran memori puncak:
- Konsumsi baterai sesi baca 30 menit:
- Render PDF halaman pertama:
- Perilaku mode OLED (konsumsi panel):
