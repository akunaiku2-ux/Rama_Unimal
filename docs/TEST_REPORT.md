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
| Sanitasi F1 + fixture | [49236567787](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49236567787), SHA `943880d` | [HASIL-CI] `success`: fmt, Clippy, uji workspace, fixture/PII, Android debug, verifikasi APK, report; release dilewati |
| Leak scan terpisah | [49236567792](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49236567792), SHA `943880d` | [HASIL-CI] `success`: selftest + pindai `docs/rea/rama` |
| APK debug per ABI (F1) | Artefak `16726009977`, verifikasi `16728240210` | [HASIL-CI] arm64-v8a 19.116.063 byte, SHA `5fed0c58dddcf6a4b0d0e8f7b923134158a7366da9127eaea88092294608b84b`; armeabi-v7a 17.182.861 byte, SHA `a2cefd66ca17b12a4e4647fc26c888e64c9915957f2281e1a3f9be43c20ee9fe`; ABI, zipalign, signing lulus |
| Workflow smoke/nightly/CodeQL | [49241055270](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49241055270), [49241055299](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49241055299), [49241055276](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49241055276), [49241055283](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49241055283), [49242392487](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49242392487) | [HASIL-CI] CI, nightly dan smoke selftest hijau; Actions/Python/Rust CodeQL hijau. Kotlin 2.5.0 ditolak oleh CodeQL stabil 2.27.6 dan nightly 20261214 (batas `<2.4.30`). Smoke live hanya `main` dan belum dijalankan |
| Hasil akhir workflow PR #75 | [49243433687](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49243433687), [49243433689](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49243433689), [49243434269](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49243434269), [49243433619](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49243433619), [49243433671](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49243433671), SHA `e450813` | [HASIL-CI] CI, nightly, smoke selftest, CodeQL dan leak scan `success`. CodeQL Actions/Python/Rust lulus; langkah analisis Kotlin `skipped` dengan anotasi peringatan versi, bukan cakupan Kotlin. Smoke live dilewati pada PR |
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
- [TERVERIFIKASI-KODE] `fuzz/`: tiga target fuzz parser (workspace
  terpisah cargo-fuzz) dijalankan harian lewat `nightly.yml`; run pertama
  [49243052875](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49243052875)
  `success` tanpa crash (D-037).
- [TERVERIFIKASI-KODE] `proptest`: lima sifat parser/helper (`squash`,
  `clip`, `absolutize`, `extract_count`, `eprint_id_from_href`) pada #84;
  lock `proptest 1.12.0` dihasilkan `lock-refresh` CI (D-037.4).
- [TERVERIFIKASI-KODE] Gerbang `material-icons-extended` di `ci.yml`
  (langkah awal `rust-check`, #86) — regresi dependensi gagal lebih dini.

## Pemetaan kebutuhan uji (§13)

| Butir | Status | Bukti / celah |
| --- | --- | --- |
| Fuzz parser (§13.2) | **Penuh** | `fuzz/` + job `nightly / fuzz`; run `49243052875` sukses |
| proptest sifat parser (§13.2) | **Penuh** | #84 — 5 sifat × 256 kasus |
| Gerbang `material-icons-extended` (§13.6) | **Penuh** | langkah `ci.yml` #86; cek statis 0 kecocokan |
| Smoke publik (§12.6) | **Penuh** | `smoke-public.yml` #87 — selftest di PR, live3 GET hanya `main` (cron pertama menyusul) |
| CodeQL (§12.5) | **Penuh** | `codeql.yml` #87 — Actions/Python/Rust; Kotlin manual-build dengan batas versi tercatat |
| Leak scan (§4.6) | **Sebagian** | `leak-scan.yml`: selftest + pindai `docs/rea/rama`; git-history/APK tidak layak jadi gate keras —48 false-positive saat diuji (D-039) |
| Parser OAI-PMH penuh | **Belum** | smoke memakai endpoint `Identify`; parser XML penuh menuntut dependensi baru — keputusan supply-chain pemilik |
| Eviction/LRU di `rama-store` | **Belum** | perlu keputusan: `rama-store` = koleksi eksplisit pengguna (D-018) — eviction = menghapus simpanan; LRU relevan hanya untuk cache bitmap pembaca (LIMITATIONS #21) |
| Resume `Range` unduh | **Penuh** | `get_bytes_to` streaming + `.part` (D-041): uji resume206/416/abaikan-Range/dest-ada lulus pada [49278538865](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49278538865) bersama seluruh job |
| Auto-relogin `rama-auth` | **Belum** | perlu keputusan: menuntut penyimpanan kredensial (berlawanan D-015: kredensial tak pernah disimpan) atau klien Basic-bawaan untuk href dashboard |
| ktlint / detekt | **Sebagian** | **ktlint = gate** (D-042, parser keluar1 bila temuan); detekt laporan `continue-on-error`: **10 temuan** (7 LongMethod, 2 Cyclomatic, 1 LargeClass) — gate detekt menyusul setelah pemecahan komponen disepakati |
| Screenshot / Baseline Profile | **Belum** | menuntut emulator/managed-device di CI (biaya run besar) — keputusan prioritas pemilik |
| Metrik perangkat | **Sebagian** | `DEVICE_TEST_PLAN.md` (#85); bukti mesin fisik tetap milik pemilik |

## Batas resmi

- [TERVERIFIKASI-KODE] Workflow auth memerlukan environment `rama-inspect`
  terlindungi, reviewer dan ref `main`; tidak dijalankan tanpa otorisasi
  pemilik. Kredensial tidak diminta/dicetak/disimpan di repo.
- [HIPOTESIS] Tidak ada klaim rilis baru atau hasil perangkat dari perubahan
  sesi ini. Bukti resmi hanya berasal dari GitHub Actions; pemeriksaan format
  lokal tidak menggantikan CI.
