# Rencana Uji Perangkat

Dokumen ini **rencana**; hasil diisi setelah pengujian nyata dengan label
`[HASIL-PERANGKAT]` (di `docs/PERFORMANCE.md` dan/atau issue berlabel
`device-test`). Belum ada hasil pada F0.

## Prasyarat (pemilik)

1. Bangun APK debug (atau release setelah F8) dari artefak Actions.
2. Instal di perangkat nyata: `adb install -r <apk>` atau salin + ketuk.
3. Perangkat uji ideal: satu arm64-v8a (utama) dan satu armeabi-v7a lama.

## Skenario

| # | Skenario | Yang dicatat |
| --- | --- | --- |
| 1 | Instal + buka pertama (splash → Beranda) | Berhasil/tidak, waktu dingin ke layar utama |
| 2 | Empat tab (Beranda, Jelajah, Tersimpan, Akun) | Navigasi, tidak ada crash |
| 3 | Gaya tema: Terang, Gelap, Senja, OLED, Material You | Kontras terbaca, aksen teal/emerald/slate |
| 4 | "Matikan animasi" aktif | Transisi seketika, tanpa hang |
| 5 | Sesi baca 30 menit (F5+) | Baterai, memori puncak |
| 6 | Buka PDF (F5+) → zoom 2–4× → geser → kembali zoom 1 | Waktu render halaman pertama; pan mengikuti jari, tepi tak keluar layar, reset saat zoom 1/ganti halaman |
| 7 | Rotasi, split-screen, layar kecil | Tidak ada kehilangan state |
| 8 | Pencarian → tombol "muat lebih banyak" (halaman kedua) | Baris bertambah **tanpa duplikat**; putus jaringan saat muat → baris merah + "Coba lagi" (D-033), offset tak hilang |
| 9 | Detail karya → "Unduh PDF" (per-bkas) → "Baca PDF" | Unduh sukses (folder aplikasi); galat jaringan → pesan galat, bukan crash; PDF terbuka di pembaca |

## Pelaporan

- Buka issue dengan template `device_test_report.md` (label `device-test`).
- Angka performa dipindahkan ke `docs/PERFORMANCE.md` dengan `[HASIL-PERANGKAT]`.
- Masalah produk dilaporkan sebagai issue bug; jangan menempelkan kredensial,
  tangkapan layar ber-PII, atau isi repositori mentah ke issue.
