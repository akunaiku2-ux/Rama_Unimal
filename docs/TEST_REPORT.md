# Laporan pengujian

Terakhir diperbarui: 2026-12-14 (UTC). Label: `[TERVERIFIKASI-KODE]`,
`[HASIL-INSPEKSI]`, `[DARI-DOKUMENTASI]`, `[HASIL-CI]`, `[HASIL-PERANGKAT]`,
`[HIPOTESIS]`.

## Bukti GitHub Actions

| Komponen | Bukti | Hasil |
| --- | --- | --- |
| Rust + Android debug, PR #69 | [49230913335](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49230913335), SHA `a89c280` | [HASIL-CI] `success`: supply-chain, fmt/clippy/test, Android debug, verifikasi APK, laporan; release dilewati pada PR |
| APK debug per ABI | Artefak `16725695183`, run 49230913335 | [HASIL-CI] arm64-v8a dan armeabi-v7a; 30.507.395 byte total; verifikasi ABI, konten terlarang, zipalign, signing lulus |
| Baseline main | [49221890477](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49221890477), SHA `a498953` | [HASIL-CI] `success`; debug/verify-debug dilewati pada push main; artefak release tersedia |
| Sanitasi F1 + fixture | Perubahan sesi ini, belum dicatat pada run di atas | [TERVERIFIKASI-KODE] uji ditambahkan; hasil CI untuk commit perubahan belum dicatat di sini |
| Inspeksi autentikasi historis | [48947693442](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/48947693442) | [HASIL-INSPEKSI] HTTP Basic/dashboard tersanitasi; `10-restricted.md` hanya menguji panduan publik, bukan Full-text terbatas |
| Perangkat fisik | Tidak ada bukti sesi ini | [HIPOTESIS] runtime FFI, login end-to-end, PDF dan metrik perangkat belum diverifikasi |

## Cakupan yang ditambahkan

- [TERVERIFIKASI-KODE] FFI: opt-in Tokio pada sembilan ekspor async dan regresi
  bare timer versus `async_compat::Compat` (commit `a89c280`).
- [TERVERIFIKASI-KODE] `rama-sanitize`: allowlist label/field, URL tanpa query,
  cookie name tanpa value, gerbang PII, fixture sintetis dashboard.
- [TERVERIFIKASI-KODE] `rama-inspect`: rute menu, label terbatas, pengecualian
  panduan, satu POST login per proses, anggaran bersama, dan origin pengalihan.
- [TERVERIFIKASI-KODE] `rama-account`: fixture sintetis memeriksa parser
  dashboard dan tautan menu tanpa data pribadi.

## Batas resmi

- [TERVERIFIKASI-KODE] Workflow auth memerlukan environment `rama-inspect`
  terlindungi, reviewer dan ref `main`; tidak dijalankan tanpa otorisasi
  pemilik. Kredensial tidak diminta/dicetak/disimpan di repo.
- [HIPOTESIS] Tidak ada klaim rilis baru atau hasil perangkat dari perubahan
  sesi ini. Bukti resmi hanya berasal dari GitHub Actions; pemeriksaan format
  lokal tidak menggantikan CI.
