# Status Proyek

Terakhir diperbarui: 2026-12-25 (UTC). Label kejujuran:
`[TERVERIFIKASI-KODE]`, `[HASIL-INSPEKSI]`, `[DARI-DOKUMENTASI]`,
`[HASIL-CI]`, `[HASIL-PERANGKAT]`, `[HIPOTESIS]`.

## Status terbaru — 2026-12-25 (UTC)

- [HASIL-CI] Main `f4f782ddff787fa63db020f07152190db0ea055b`:
  CI [51760483641](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/51760483641),
  CodeQL `51760483662`, dan leak scan `51760483650` sukses.
- [HASIL-CI] Probe server nyata
  [51760234344](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/51760234344)
  sukses, termasuk asersi penulis+tahun hasil pencarian.
- [HASIL-CI] Rilis pemilik
  [v1.0.10](https://github.com/akunaiku2-ux/Rama_Unimal/releases/tag/v1.0.10)
  dari commit `a6a6af6`, run `51780396175`, sukses; APK arm64 6.965.771 B
  dan armeabi-v7a 5.014.181 B, keduanya lolos R8, zipalign 16 KB,
  apksigner, dan pemindaian konten.
- [TERVERIFIKASI-KODE] Pekerjaan lanjutan mengaktifkan BibTeX end-to-end
  (`rama-cite` → UniFFI → clipboard Android) dan persistensi pengaturan
  tampilan lokal; bukti CI menyusul pada PR aktif.

- [TERVERIFIKASI-KODE] Pekerjaan lanjutan menambahkan pembaca EPUB 2/3 lokal:
  validasi ZIP berukuran terbatas, parsing aman container/OPF/spine, navigasi
  bab, integrasi unduh/detail/Tersimpan, serta uji JVM. Tidak ada WebView,
  eksekusi skrip, atau pengiriman isi buku. Bukti CI/rilis menyusul.

- [TERVERIFIKASI-KODE] Pekerjaan berikutnya menambahkan impor PDF/EPUB dari
  document picker: salin terbatas 64 MiB, validasi signature, sanitasi nama,
  nama duplikat deterministik, dan berkas `.part` yang dibersihkan saat gagal.
  Tab Tersimpan membuka hasil impor langsung; uji JVM mencakup sukses/gagal.

## Riwayat sesi — 2026-12-14 (UTC)

- [TERVERIFIKASI-KODE] Branch aktif `arena/704dc90c-rama-unimal`, basis
  `a4989531183a1dcb5e218f4b1f65e01074ea7e3c`; issue pelacakan
  [#68](https://github.com/akunaiku2-ux/Rama_Unimal/issues/68).
- [HASIL-CI] Run terakhir `main` pada basis:
  [49221890477](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49221890477),
  SHA `a4989531183a1dcb5e218f4b1f65e01074ea7e3c`, `success`;
  artefak `apk-release`, `apk-verify-release`, `r8-mapping`.
- [TERVERIFIKASI-KODE] PR #66 (sesi `arena/3b38b920`) **sudah MERGED** →
  main `2207cb3`; disusul PR #67 (sesi `arena/d3cc4ed5`) dan PR #69 (sesi
  `arena/704dc90c`, pelacakan [#68](https://github.com/akunaiku2-ux/Rama_Unimal/issues/68))
  → main `da4db22`. [HASIL-CI] Kegagalan Clippy run `49229806990`
  (`manual implementation of a no-op waker`) sudah diperbaiki dengan
  `Waker::noop()`; jalur lintas-sesi kini memakai uji atribut
  `semua_ekspor_async_menyatakan_runtime_tokio` + uji polling thread tanpa
  reactor.
- [HASIL-CI] PR [#69](https://github.com/akunaiku2-ux/Rama_Unimal/pull/69),
  commit `a89c280`, run [49230913335](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49230913335):
  `success` (supply-chain, Rust fmt/clippy/test, Android debug, verifikasi APK,
  laporan); release build/verifikasi dilewati pada PR. Artefak debug
  `16725695183` (30.507.395 byte) memuat `arm64-v8a` dan `armeabi-v7a`.
  SHA arm64 `74f6d72a3a71594cec402fd6bcbb8290468d50f069c15acad4618e098d54dba3`;
  v7a `83093702b0c606596583d7c7bd8ac4950a3685b8c87b7a20cc25f5a08573dba6`.
- [TERVERIFIKASI-KODE] Laporan F1 yang tersimpan tidak membuktikan unduhan
  Full-text terbatas: `10-restricted.md` hanya menguji panduan publik dan
  mendapat 404 pada HEAD. F1 **tidak dinyatakan lengkap** untuk gerbang sesi
  ini; inspeksi autentikasi memerlukan lingkungan yang sudah ditinjau dan
  persetujuan pemilik, bukan kredensial dalam percakapan.
- [TERVERIFIKASI-KODE] Sanitasi F1: `rama-sanitize`, fixture dashboard sintetis,
  gerbang PII Rust/Python, `leak-scan.yml`, dan `docs/TEST_REPORT.md`
  ditambahkan pada PR [#72](https://github.com/akunaiku2-ux/Rama_Unimal/pull/72).
  Inspeksi auth membandingkan GET anonim vs ber-sesi untuk `Full-text.pdf`
  berlabel terbatas, maksimal tiga karya publik terbaru selain panduan.
  [HASIL-CI] commit `943880d`, run [49236567787](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49236567787)
  `success` (Rust, fixture/PII, Android debug, verifikasi APK, report); leak-scan
  [49236567792](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49236567792)
  `success`. Artefak debug `16726009977`; verifikasi `16728240210`.
  `smoke-public.yml`, `nightly.yml`, dan `codeql.yml` ditambahkan setelahnya
  pada PR [#75](https://github.com/akunaiku2-ux/Rama_Unimal/pull/75).
  [HASIL-CI] commit `e450813`: CI, nightly, smoke selftest, leak scan dan
  CodeQL `success` (run `49243433687`, `49243433689`, `49243434269`,
  `49243433671`, `49243433619`). CodeQL Actions/Python/Rust lulus; Kotlin 2.5.0
  ditolak stabil 2.27.6 dan nightly 20261214 (batas `<2.4.30`), sehingga
  langkah analisis Kotlin dilewati dengan peringatan. Smoke live belum
  dijalankan. Isu F1:
  [#73](https://github.com/akunaiku2-ux/Rama_Unimal/issues/73). Celah fitur
  lain dicatat di LIMITATIONS.
- [HASIL-CI] Perbaikan FFI sudah ber-APK: rilis **v1.0.4** (PR #66 →
  `2207cb3` + #67/#69 → `da4db22`) terbit dengan run rilis `49231899613`
  sukses; CI pascamerge `main` `49232498487` sukses (R8 + verifikasi).
  [HASIL-CI] PR #74 (`b5b4549`) menambah uji **jalur FFI penuh** dari
  thread tanpa runtime (`core/rama-ffi-path-test/tests/ffi_device_path.rs`:
  panggil scaffolding sungguhan → poll → kontinuasi → cancel/free) — lulus
  `rust-check`.
  [HIPOTESIS] Hasil di perangkat belum dilaporkan pemilik.

## Ringkasan

| Fase | Status | Keterangan |
| --- | --- | --- |
| F0 — bootstrap repo + CI | **LULUS** | Bukti di bawah |
| F1 — inspeksi RAMA (read-only) | **historis selesai; gerbang sesi ini terbuka** | Laporan publik run **48935103833** (42/60) + autentikasi run **48947693442** (7/60) → `docs/rea/rama/` (00–10 + ringkasan), lolos gerbang PII pada masanya; `10-restricted.md` hanya panduan publik, bukan bukti `Full-text.pdf` terbatas |
| F2 — UI aplikasi (statis/mock) | **LULUS** | Cakupan pemilih (D-016): 4 tab + detail + pencarian + pengaturan; fixture dummy; tanpa dependensi baru. [HASIL-CI] run **49006424030** (head `7a26d24`): 5/5 job hijau — compile, 18 uji unit JVM, lint, assembleDebug, verifikasi APK |
| F3 — inti Rust (9 crate) | **LULUS** | `rama-http` (aturan jaringan, D-017), `rama-parse`, `rama-browse`, `rama-search`, `rama-auth` (D-015), `rama-account`, `rama-cite` (D-019), `rama-store` (D-018), `rama-download` (D-020). [HASIL-CI] PR #22/#23/#24/#25 → main `973eefc`; run hijau: **49011566247**, **49013065930**, **49015087689**, **49017132060** (5/5 job, uji workspace lulus) |
| F4 — performa (baseline) | **LULUS** | Bagian F4 fase gabung F4+F5 (D-021, D-022): baseline [HASIL-CI] run pascamerge F3 **49019066079** — APK debug 13,39/13,24 MB per ABI (+0,18 MB vs F0), wall CI 3m31s; anggaran debug ≤14,5 MB/ABI; `DEVICE_TEST_PLAN.md` siap untuk metrik perangkat |
| F5 — baca/PDF (gabungan, D-021) | **LULUS** | Bagian PDF fase gabungan: PR-a **#28** parse tautan dokumen + FFI `download_document` (allowlist host RAMA, D-023) [HASIL-CI] **49024910226**; PR-b **#29** pembaca Android `PdfRenderer` self-contained (D-024) + 5 uji `ReaderModelTest` [HASIL-CI] **49026881677**; pascamerge PR-b **49027341687** — semua 5/5 job hijau. Ringkasan ekstraktif lokal telah dirilis; pembaca EPUB teks lokal sedang diverifikasi pada pekerjaan lanjutan |
| F6 — akun/login (D-025) | **LULUS** | PR **#31** login HTTP Basic + struktur dashboard baca-saja (squash → main `de24f3c`) [HASIL-CI] **49080008296** (5/5) + pascamerge **49080145222**; PR susulan memulihkan `verification-metadata.xml` hasil regenerasi CI + dokumen F6 |
| F7 — audit keamanan (D-026) | **LULUS** | `docs/SECURITY_AUDIT.md`: 6 jaminan SECURITY.md → 5 LULUS, 1 tak sesuai tulisan (F-01); 7 temuan tanpa kritis (F-02 dipulihkan, F-03 diperbaiki). Basis bukti [HASIL-CI] **49082704438** |
| F8 — R8 + rilis < 15 MB (D-027) | **LULUS** | APK release **6,34 MB** arm64 / **4,57 MB** v7a (< 15 MB); WebView bersih tanpa pengecualian; UniFFI+JNA bertahan R8 [HASIL-CI] run **49089287783** |
| F9 — rilis resmi (D-028) | **LULUS** | `release.yml` (tag `vX.Y.Z` → APK + `SHA256SUMS`); **rilis pertama [v0.1.0](https://github.com/akunaiku2-ux/Rama_Unimal/releases/tag/v0.1.0)** ditandatangani keystore pemilik (sidik jari cocok) [HASIL-CI] run **49103286276** |

## Bukti gerbang F0 [HASIL-CI]

Run pertama yang hijau penuh dengan artefak APK:

- **Run:** [48917397773](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/48917397773)
- **Commit:** `6d02d04307fcad9d0efa098379a6ba5f0bc4efa7`
- **Kesimpulan:** `success` — semua job hijau, artefak `apk-debug` LULUS verifikasi.

Konfirmasi pada pohon akhir (dokumen F0 + `verification-metadata.xml` aktif):

- **Run:** [48918751299](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/48918751299)
- **Commit:** `cf6c4d5a0e0d10f7ba9fb84e11f59de6e4eaf3ee`
- **Kesimpulan:** `success` — semua job hijau.

Rincian run hijau pertama:

- **Run:** [48917397773](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/48917397773)
- **Commit:** `6d02d04307fcad9d0efa098379a6ba5f0bc4efa7` (cabang
  `arena/3b38b920-rama-unimal`)
- **Kesimpulan:** `success` — kelima job hijau:
  `rust / fmt + clippy + test`, `rust / supply-chain (deny + audit)`,
  `android / APK debug`, `apk / verifikasi`, `report / ci-report + outbox`.
- **Artefak:** `apk-debug` (26.102.278 byte total, 2 APK):
  - `RAMA-UNIMAL-debug-6d02d04-app-arm64-v8a-debug.apk` — 13.847.275 byte
    (13,21 MB), SHA-256 `29b5899fc2da4f0f0112aadc459d3f2685b6c8022c5a22116769aae05be9b261`
  - `RAMA-UNIMAL-debug-6d02d04-app-armeabi-v7a-debug.apk` — 13.686.969 byte
    (13,05 MB), SHA-256 `7ca19a9c4c0963c291456a67d35f29e01d87e60e30edd171f6433ee183fb9818`
  - Pemeriksaan `apk / verifikasi`: **LULUS** — ABI tunggal per APK,
    `zipalign -c -P 16`, `apksigner verify`, pemindaian konten terlarang
    (catatan `LinkifyCompat`, lihat D-013).
- **Artefak lain:** `android-test-results`, `apk-verify`,
  `gradle-verification-metadata` (di-commit ke `android/gradle/`),
  `rust-dependency-tree`.
- **Log & laporan:** kanal outbox git notes
  `refs/notes/ci-out/48917397773` (lihat [CI_ARCHITECTURE.md](CI_ARCHITECTURE.md)).

## Bukti gerbang F3 [HASIL-CI]

Empat PR cabang (squash-merge ke `main`), masing-masing dengan run hijau
penuh (5 job: rust fmt+clippy+test, supply-chain, android APK, verifikasi
APK, report):

| PR | Isi | Run hijau | Hasil squash di main |
| --- | --- | --- | --- |
| #22 | `rama-http` + `rama-parse` + DTO (PR-A) | [49011566247](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49011566247) — 34 uji workspace lulus | `a7e5c55` |
| #23 | `rama-browse` + `rama-search` (PR-B) | [49013065930](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49013065930) | `a4c0cdd` |
| #24 | `rama-auth` + `rama-account` + `rama-cite` (PR-C) | [49015087689](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49015087689) | `c4efe17` |
| #25 | `rama-store` + `rama-download` + `get_bytes` (PR-D) | [49017132060](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49017132060) | `973eefc` |

- `Cargo.lock` diperbarui dari artefak `cargo-lock` setiap run (kanal
  outbox git notes); 9 anggota `core/*` aktif di workspace.
- Keputusan F3: D-017…D-020 di [DECISION_LOG.md](DECISION_LOG.md);
  keterbatasan F3 no. 14–19 di [LIMITATIONS.md](LIMITATIONS.md).
- Gerbang F3 ditutup dengan tag `gate-f3` pada pohon `main` setelah CI
  pascamerge dokumen ini hijau.

## Bukti gerbang F5 [HASIL-CI]

Fase gabung F4+F5 (D-021): bagian PDF dikerjakan dua PR cabang
(squash-merge ke `main`), masing-masing dengan run hijau penuh:

| PR | Isi | Run hijau | Hasil squash di main |
| --- | --- | --- | --- |
| #28 | `parse_document_links` + `rama-ffi::download_document` (D-023) | [49024910226](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49024910226) — uji workspace + 3 uji unduh server lokal lulus | `4dbddf3` |
| #29 | Pembaca Android `PdfRenderer` + `ReaderModel` (D-024) | [49026881677](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49026881677) — 5 uji `ReaderModelTest` + lint + assembleDebug lulus | `8536d53` |
| — | CI pascamerge PR #29 di `main` | [49027341687](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49027341687) — 5/5 job hijau | — |

- Keputusan F5: D-023, D-024 di [DECISION_LOG.md](DECISION_LOG.md);
  keterbatasan F5 no. 20–25 di [LIMITATIONS.md](LIMITATIONS.md).
- Metrik render PDF di perangkat tetap
  `[BELUM DIVERIFIKASI DI PERANGKAT]` (`DEVICE_TEST_PLAN.md` skenario 6–7).
- Gerbang F5 ditutup dengan tag `gate-f5` pada pohon `main` setelah CI
  pascamerge dokumen ini hijau.

## Bukti gerbang F6 [HASIL-CI]

Fitur akun/login (keputusan pemilik, D-025) — squash-merge ke `main`:

| Langkah | Isi | Run hijau | Hasil squash di `main` |
| --- | --- | --- | --- |
| PR #31 | `rama-auth::login` (uji header `Basic dTpw`) + `rama-account::parse_dashboard` + FFI `login_dashboard` (3 uji) + `LoginModel` (4 uji JVM) + UI Akun; fix outbox untuk rerun | [49080008296](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49080008296) — 5/5 job hijau | `de24f3c` |
| — | CI pascamerge squash PR #31 di `main` | [49080145222](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49080145222) — sukses (6m59s) | — |
| PR #32 | Pemulihan `verification-metadata.xml` + dokumen F6 | [49081683475](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49081683475) — 5/5 job hijau (verifikasi Gradle aktif) | `51a8e7a` |
| — | CI pascamerge squash PR #32 di `main` | [49081788970](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49081788970) — 5/5 job hijau | — |

Catatan insiden & pemulihan [HASIL-CI]:

- Dependabot #2 (kotlin/compose 2.5.0) di-merge pemilik saat `main`
  masih merah: run **49074177642** gagal — checksum 2.5.0 tidak ada di
  `verification-metadata.xml`.
- Regenerasi memakai mekanisme CI bawaan: file dihapus → `--write-verification-metadata sha256` (kini juga dipasang ke lint/test)
  → artefak `gradle-verification-metadata` dari run **49080008296**
  (398 komponen, selisih 2.4.21→2.5.0 murni 1:1); pemulihan file +
  penghapusan langkah cetak sementara lewat PR susulan.
- Run **49079019506** gagal karena Maven Central 429 (rate-limit)
  lalu sukses lewat rerun; `outbox_push.sh` kini force-push agar rerun
  run yang sama tidak ditolak non-fast-forward.
- Gerbang F6 ditutup dengan tag `gate-f6` (`51a8e7a`) setelah CI
  pascamerge dokumen ini [49081788970](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49081788970)
  hijau 5/5.

## Bukti gerbang F7 [HASIL-CI]

Audit keamanan (`docs/SECURITY_AUDIT.md`, D-026) — PR dokumen + perbaikan F-03 (`!!`):

| Langkah | Isi | Run hijau | Hasil squash di `main` |
| --- | --- | --- | --- |
| PR F7 | Audit 6 jaminan + 7 temuan; hapus `!!` `BrowseRoute`; STATUS/LIMITATIONS/D-026 | [49084192509](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49084192509) — 5/5 job hijau | `4616dd5` |
| — | CI pascamerge squash PR F7 di `main` | [49084565132](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49084565132) — 5/5 job hijau | — |

- **Bukti utama audit:** run
  [49082704438](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49082704438)
  (pascamerge `gate-f6`, 5/5) — artefak `apk-verify` (kedua ABI LULUS),
  `rust-dependency-tree` (20 paket), `verification-metadata` (398
  komponen).
- **Gerbang F7** ditutup dengan tag `gate-f7` pada pohon `main` setelah
  CI pascamerge dokumen ini hijau; isi audit tidak bergantung pada hasil
  run baru.

## Bukti gerbang F8 [HASIL-CI]

Rilis R8 + ukuran keras < 15 MB (D-027) — squash-merge ke `main`:

| Langkah | Isi | Run hijau | Hasil squash di `main` |
| --- | --- | --- | --- |
| PR #36 | Job `android / APK release` + `apk / verifikasi rilis`; keystore ephemeral; perbaikan F-04 & F-07 | [49088457106](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49088457106) — 7/7 job hijau (push [49088451539](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49088451539) juga 7/7) | `73f3be9` |
| — | CI pascamerge squash PR #36 di `main` | [49089287783](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49089287783) — 7/7 job hijau | — |

- **Hasil verifikasi rilis** (artefak `apk-verify-release`, run 49088457106):
  - arm64-v8a **6,34 MB** (6.649.519 byte, SHA-256 `d502dd22…`);
    armeabi-v7a **4,57 MB** (4.792.909 byte, `8f9d7d55…`) — keduanya
    **< 15 MB** ✓.
  - Pemindaian konten **bersih tanpa pengecualian** — kelas
    WebView/`LinkifyCompat` tak ada di dex release (D-013 terverifikasi;
    F-06 selesai untuk sisi statis).
  - Kelas `uniffi` + `com.sun.jna` **bertahan R8** (D-012 terverifikasi
    statis; pemuatan runtime tetap `[HIPOTESIS]` → uji perangkat).
  - zipalign 16 KB + `apksigner verify` lulus (keystore ephemeral CI).
  - Artefak `r8-mapping` (mapping.txt, usage.txt, …) tersimpan di outbox.
- **Gerbang F8** ditutup dengan tag `gate-f8` pada pohon `main` setelah
  CI pascamerge dokumen ini hijau.

## Bukti gerbang F9 [HASIL-CI]

Rilis resmi (D-028) — pemicu tag `vX.Y.Z` → build + tanda tangan + terbit:

| Langkah | Isi | Run hijau | Hasil |
| --- | --- | --- | --- |
| PR #38 | `release.yml` + D-028 | [49101134677](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49101134677) — 7/7 job hijau | squash `64622eb` → pascamerge [49101231641](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49101231641) 7/7 |
| Dispatch dry-run | bangun + tanda tangan, tanpa terbit | [49101652118](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49101652118) — success; `publish` skipped; mode **pemilik** + sidik jari cocok | — |
| Rilis percobaan | `publish` gagal — `gh` tanpa konteks repo (tanpa checkout) | [49102324204](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49102324204) — build success, publish **gagal** → temuan F-08, diperbaiki #39 | — |
| PR #39 | fix `GH_REPO` pada job publish | [49102812217](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49102812217) — 7/7 job hijau | squash `3de60e5` → pascamerge [49103235944](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49103235944) 7/7 |
| **Rilis v0.1.0** | tag `v0.1.0` di `3de60e5` | [49103286276](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49103286276) — **kedua job success** | **[Rilis v0.1.0](https://github.com/akunaiku2-ux/Rama_Unimal/releases/tag/v0.1.0)** terbit 2026-12-13 11:25 UTC |
| Pasca-rilis **D-029** (laporan uji perangkat pemilik) | PR #41 — keep-rule `consumerProguardFiles` + ketahanan FFI + sentinel CI | PR CI [49106476471](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49106476471) — **7/7** (kelas penanda lulus); rilis [49107057086](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49107057086) **sukses setelah rerun** (percobaan pertama flaky di Assemble R8 — kode identik lulus di PR #41) | **[Rilis v0.1.1](https://github.com/akunaiku2-ux/Rama_Unimal/releases/tag/v0.1.1)** terbit 2026-12-13 |
| **Rilis v0.1.2** | tag `v0.1.2` di `44719ea` (PR #55–#57: data jelajah nyata + login dashboard longgar + Versi aplikasi) | pascamerge CI **14/14**; rilis [49148384822](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49148384822) **sukses setelah rerun** (flaky Assemble R8 pola D-029) — sidik jari pemilik `6c56e282…f201` cocok | **[Rilis v0.1.2](https://github.com/akunaiku2-ux/Rama_Unimal/releases/tag/v0.1.2)** terbit 2026-12-13 |
| **Rilis v1.0.0 (final)** | tag `v1.0.0` di `5de106c` (PR #58 / D-030: Tersimpan nyata + 6 perbaikan QA) | pascamerge CI **16/16**; rilis [49154663665](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49154663665) **sukses pertama kali** — sidik jari pemilik `6c56e282…f201` cocok (update-in-place dari v0.1.x, `versionCode` 10000) | **[Rilis v1.0.0](https://github.com/akunaiku2-ux/Rama_Unimal/releases/tag/v1.0.0)** terbit 2026-12-13 |
| **Rilis v1.0.1** | tag `v1.0.1` di `2526bbc` (PR #60 / D-031: retry transport 3x + anggaran unduhan tanpa batas + probe jalur aplikasi) | pascamerge CI **hijau**; rilis [49167957551](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49167957551) **sukses** — sidik jari pemilik `6c56e282…f201` cocok (update-in-place dari v1.0.0, `versionCode` 10001) | **[Rilis v1.0.1](https://github.com/akunaiku2-ux/Rama_Unimal/releases/tag/v1.0.1)** terbit 2026-12-13 |
| **Rilis v1.0.2** | tag `v1.0.2` di `d3fd604` (PR #62 / D-032: ulang-otomatis lapis UI 3×, connect_timeout 8 dtk, timeout jelajah 10 dtk) | pascamerge CI **hijau**; rilis [49211629703](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49211629703) **sukses** | **[Rilis v1.0.2](https://github.com/akunaiku2-ux/Rama_Unimal/releases/tag/v1.0.2)** terbit 2026-12-13 |
| **Rilis v1.0.3** | tag `v1.0.3` di `6b891b7` (PR #63 / D-033: audit penuh jalur galat — penyebab tampil di layar, klasifikasi DNS/TLS/timeout, HTTP/1.1, normalisasi HTTP→HTTPS, sniff JSON) | pascamerge CI **hijau**; rilis [49217885303](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49217885303) **sukses** — arm64 6.879.971 B (isi bertambah dari v1.0.2) | **[Rilis v1.0.3](https://github.com/akunaiku2-ux/Rama_Unimal/releases/tag/v1.0.3)** terbit 2026-12-13 |
| **Rilis v1.0.4** | tag `v1.0.4` di `2207cb3` (PR #66 / D-035: opt-in `async_runtime = "tokio"` pada 9 export async — akar bug "no reactor" di perangkat; dilengkapi #67/#69 di `da4db22`) | pascamerge CI **hijau** (`49232498487` — R8 + verifikasi rilis); rilis [49231899613](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49231899613) **sukses** — arm64 6.941.331 B | **[Rilis v1.0.4](https://github.com/akunaiku2-ux/Rama_Unimal/releases/tag/v1.0.4)** terbit 2026-12-14 |
| **Rilis v1.0.5** | tag `v1.0.5` di `26c9d79` (PR #78 / D-033 lanjutan: kegagalan "muat lebih banyak" pencarian kini tampil + retry; memuat #71 sinkron dokumen & #74 uji jalur FFI penuh) | pascamerge CI **hijau** (`49245620781` — R8 + verifikasi rilis); rilis [49246810054](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49246810054) **sukses** — arm64 6.944.231 B | **[Rilis v1.0.5](https://github.com/akunaiku2-ux/Rama_Unimal/releases/tag/v1.0.5)** terbit 2026-12-14 |
| **Rilis v1.0.6** | tag `v1.0.6` di `3ceb0a3` (PR #82: `distinctBy id` antar halaman pencarian — mencegah key LazyColumn ganda/force-close saat server menindihkan hasil; uji paginasi probe server-nyata; LIMITATIONS #15/#22/#23 ditutup; memuat #84/#86 sesi lain) | pascamerge CI **hijau** (`49255990635`); rilis [49257027379](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49257027379) **sukses** — arm64 6.944.231 B | **[Rilis v1.0.6](https://github.com/akunaiku2-ux/Rama_Unimal/releases/tag/v1.0.6)** terbit 2026-12-14 |
| **Rilis v1.0.7** | tag `v1.0.7` di `c1cd253` (PR #89: geser-pijah pan saat zoom pembaca — LIMITATIONS #20; #90: uji query khusus server-nyata (D-022); memuat #87 sesi lain) | pascamerge CI **hijau** (`49263136403`); rilis [49263800162](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/49263800162) **sukses** — arm64 6.944.231 B | **[Rilis v1.0.7](https://github.com/akunaiku2-ux/Rama_Unimal/releases/tag/v1.0.7)** terbit 2026-12-14 |

- **Isi rilis:** `RAMA-UNIMAL-v0.1.0-app-arm64-v8a-release.apk`
  (6.649.507 byte) + `RAMA-UNIMAL-v0.1.0-app-armeabi-v7a-release.apk`
  (4.792.897 byte) + `SHA256SUMS`; catatan rilis memuat sidik jari
  keystore pemilik `6c56e282…f201` dan tautan run verifikasi.
- **Gerbang F9** ditutup dengan tag `gate-f9` pada pohon `main` setelah
  CI pascamerge dokumen ini hijau.

## Riwayat run (urutan)

| Run | Commit | Hasil | Penyebab kegagalan |
| --- | --- | --- | --- |
| 48909959282 | 6c17d16 | gagal | `cargo-audit` (versi pin tak ada), SDK/NDK |
| 48910632773 | 858f08d | gagal | `severity` problem matcher Kotlin; cargo-audit |
| 48910890620 | 9142f18 | gagal | `cargo ndk`: NDK 28.2 tak terpasang (paket SDK batal) |
| 48912077347 | (docs) | gagal | sama, log tak terkumpul (escape sequence) |
| 48912980970 | (fix audit/matcher) | gagal | `Symbols.kt` (receiver lambda), `Motion.kt` |
| 48914720539 | (fix compile) | gagal | AAR metadata: compose minta compileSdk 37.1+ |
| 48915465015 | (compileSdkMinor) | gagal | verifikasi APK: rujukan WebView |
| 48916773299 | (diagnostik) | gagal | sama; penyebab teridentifikasi: `LinkifyCompat` |
| 48917397773 | 6d02d04 | **sukses** | — |
| 48918751299 | cf6c4d5 | **sukses** | konfirmasi pohon dokumen + verifikasi Gradle |

## Yang sudah terbukti [HASIL-CI]

- Rust: `cargo fmt --check`, `clippy -D warnings`, `test`, `cargo deny`,
  `cargo audit` lulus pada `Cargo.lock` berisi 94 paket.
- Build Android: `cargo ndk` menghasilkan `librama_ffi.so` untuk arm64-v8a
  (355.640 byte) dan armeabi-v7a (244.476 byte); binding Kotlin UniFFI
  dibangkitkan dan dikompilasi; Compose/Material3 1.5.0 terkompilasi.
- Pemeriksaan APK: penjajaran 16 KB, tanda tangan, ukuran, ABI.
- Kanal outbox git notes bekerja end-to-end.

## Pertanyaan terbuka (butuh keputusan/tindakan pemilik)

1. ~~**`robots.txt` melarang `/cgi/`**~~ — **SELESAI (2026-12-12)**: pemilik
   menyatakan sudah meminta izin ke pengelola RAMA dan memerintahkan lanjut;
   keputusan tercatat di D-014 (batas kecepatan tetap berlaku).
2. **Dependabot & secret scanning** — status di pengaturan repo tidak dapat
   dibaca dari agen (API 403); lihat `docs/REPO_SETUP.md`.
3. **Token GitHub** dinyatakan habis 2026-12-12 08:45 UTC, namun operasi
   git/gh **terbukti masih berfungsi 2026-12-14** (push/merge sesi ini) —
   bila kelak dapat 401, sambungkan ulang GitHub di Arena.
4. ~~**Runner → rama.unimal.ac.id**~~ — **SELESAI (2026-12-12)**: teruji
   berulang dari CI (run 48927289452 s/d 48935103833, sukses).
5. ~~**Inspeksi autentikasi (F1)**~~ — **SELESAI (2026-12-12)**: owner
   memasang secret `RAMA_TEST_USER`/`RAMA_TEST_PASS` pada environment
   `rama-inspect`; run **48947693442** sukses (7/60 permintaan) → laporan
   08-login (tantangan HTTP Basic), 09-dashboard (struktur), 10-restricted
   (HEAD 404 tanpa pengalihan) di `docs/rea/rama/`.

## Belum diverifikasi

- Seluruh metrik perangkat: `[BELUM DIVERIFIKASI DI PERANGKAT]`
  (lihat [PERFORMANCE.md](PERFORMANCE.md)).
- Aturan R8 `consumer-rules.pro` dan build release: **terverifikasi sejak
  F8** — pemindaian ketat + pemeriksaan keep-rule berjalan di `apk_verify`
  pada setiap rilis (v0.1.1 s/d v1.0.7).
- Materi release notes material3 1.5.0 tidak dibaca; API dipakai diverifikasi
  lewat referensi `developer.android.com` saat dipakai.
