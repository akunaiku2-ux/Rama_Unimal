# Arsitektur CI

Semua pekerjaan build dan pengujian berjalan di GitHub Actions pada runner
`ubuntu-latest`. Tidak ada server build lain.

## Prinsip

| Prinsip | Penerapan |
| --- | --- |
| Izin minimum | setiap workflow menetapkan `permissions:`; bawaan `contents: read` |
| Action pihak ketiga di-pin | semua `uses:` memakai commit SHA penuh beserta komentar versi |
| Tanpa eksekusi kode fork yang memakai secret | tidak ada `pull_request_target` atau `workflow_run` |
| Tanpa kredensial di checkout | `persist-credentials: false` kecuali pada job yang memang mendorong ref |
| Batas waktu dan konkurensi | `timeout-minutes` per job; `concurrency` dengan `cancel-in-progress` |
| Tanpa `curl \| sh` | paket SDK dipasang lewat `sdkmanager`; alat Rust dipasang lewat `cargo install --locked` dari crates.io (checksum diverifikasi indeks crates.io) |
| Bukti yang dapat diaudit | laporan tiap run: `ci-report.md`, anotasi, dan git notes |

## `ci.yml`

Dijalankan pada `push` ke `main`/`master`, pada `pull_request` ke `main`,
dan secara manual. Cabang kerja TIDAK memicu `push` — satu PR hanya
menghasilkan satu run (tanpa duplikasi `push` + `pull_request`), dan
`concurrency` per (`github.workflow`, `github.ref`) dengan
`cancel-in-progress: true` membatalkan build lama saat commit baru.

```text
(pull_request)  rust-check ──► android-debug ──► apk-verify ──┐
(push utama)    rust-check ──► android-release ─► apk-verify-release ─┤
              rust-supply ─────────────────────────────────────┘
                                     └─► report (ci-report + outbox)
```

Build APK dipisah per peristiwa: **PR hanya `assembleDebug`**; **push ke
utama hanya `assembleRelease` (R8)** — job turunan ikut terlewat otomatis
lewat mekanisme `needs`, dan `report` tetap berjalan (`if: always()`).

| Job | Isi |
| --- | --- |
| `rust / fmt + clippy + test` | `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked`, serta artefak `rust-dependency-tree` sebagai bukti versi yang ter-resolve |
| `rust / supply-chain (deny + audit)` | `cargo-deny` (lisensi, advisory, sumber) dan `cargo-audit` (basis data RustSec) |
| `android / APK debug` | **hanya `pull_request`**: `cargo ndk` untuk `arm64-v8a` dan `armeabi-v7a`, pembangkitan binding Kotlin UniFFI, `assembleDebug`, `lintDebug`, `testDebugUnitTest`; artefak `apk-debug` |
| `android / APK release` | **hanya `push` ke utama**: `assembleRelease` (R8 + shrink) dengan kunci sementara CI; artefak `apk-release` + peta R8 |
| `apk / verifikasi` | **hanya `pull_request`**: ABI yang diizinkan, `zipalign -c -P 16`, `apksigner verify`, ukuran, pemindaian konten terlarang |
| `apk / verifikasi rilis` | **hanya `push` ke utama**: pemeriksaan yang sama terhadap APK release |
| `report / ci-report + outbox` | laporan status job/langkah, ekor log langkah yang gagal (diredaksi), dan penyimpanan keluaran ke git notes |

`Cargo.lock` dihasilkan CI bila belum ada dan disalurkan lewat outbox untuk
di-commit. Setelah ada, semua build memakai `--locked`.

## Cache (waktu & kuota)

| Teknologi (terbukti ada) | Action cache | Dipakai di |
| --- | --- | --- |
| Rust — registry + `target/` | `Swatinem/rust-cache` | `rust-check`, `rust-supply`, `android-*`, `release` |
| Gradle — dependensi + wrapper | `gradle/actions/setup-gradle` (`cache-read-only` pada PR — PR tak menulis cache) | `android-debug`, `android-release`, `release` |
| Binari alat cargo | `actions/cache` pada `~/.cargo/bin/cargo-audit` dan `cargo-ndk` (dipasang sekali, dipakai ulang via guard `command -v`) | `rust-supply`, `android-*`, `release` |

Sengaja TIDAK dipasang: cache untuk Node.js/Python/Flutter (teknologi
tersebut tidak ada di repo), `cache:` pada `setup-java` (dobel dengan
`setup-gradle`), dan cache SDK/NDK (unduhan dari Google CDN sudah cepat;
menyimpan ~3 GB justru memakan kuota).

## Kanal umpan balik: git notes

Lingkungan agen tidak dapat mengunduh artefak atau log Actions. Karena itu job
`report` menyimpan keluarannya sebagai git notes:

- Ref: `refs/notes/ci-out/<run_id>`.
- Catatan yang menempel pada commit run memuat indeks `sha  jalur-berkas`.
- Setiap berkas lain disimpan sebagai catatan pada SHA blob-nya sendiri.

Pemakaian dari klon repo:

```bash
git fetch origin refs/notes/ci-out/<run_id>:refs/notes/ci-out/<run_id>
git notes --ref=ci-out/<run_id> show <commit-run>        # indeks
git notes --ref=ci-out/<run_id> show <sha-pada-indeks>   # isi berkas
```

Hanya teks yang sudah diredaksi yang disimpan; APK tidak disalurkan lewat kanal
ini. Ref yang sudah dikonsumsi dapat dihapus dengan
`git push origin --delete refs/notes/ci-out/<run_id>`.

## Problem matcher

`.github/problem-matchers/rust.json` dan `kotlin.json` mengubah baris galat
`rustc` dan `kotlinc` menjadi anotasi check run, sehingga galat kompilasi dapat
dibaca langsung lewat API GitHub tanpa mengunduh log.

## Workflow lain

| Workflow | Pemicu | Fungsi |
| --- | --- | --- |
| `inspect-public.yml` | manual (`workflow_dispatch`) | Inspeksi RAMA bersifat baca-saja pada jalur yang diizinkan `robots.txt` |
| `inspect-auth.yml` | manual, environment `rama-inspect` | Inspeksi terautentikasi baca-saja (perlu secret dan persetujuan pemilik) |
| `probe-app.yml` | manual | Uji integrasi fungsi aplikasi terhadap server RAMA nyata (termasuk paginasi `search_offset`) |
| `smoke-public.yml` | manual/mingguan; PR hanya saat skrip/workflow berubah | Uji kebijakan tanpa jaringan pada PR; live hanya `main`, tiga GET publik, jeda 1,1 detik, robots dihormati |
| `nightly.yml` | harian (`17 2 * * *`)/manual; PR saat berkas terkait berubah | Lima job paralel tanpa RAMA: uji workspace + fixture + PII, cargo-deny + cargo-audit (advisory baru), fuzz singkat parser (offline,45 detik/target), laporan ukuran `.so` per ABI, catatan `cargo update --dry-run` |
| `codeql.yml` | PR/push `main`, mingguan/manual | Analisis Actions, Python, Rust, dan Kotlin; `security-events: write` hanya pada job analisis |
| `release.yml` | tag `v*`; manual (uji tanpa terbit) | Build release, tanda tangan, checksum, GitHub Release; `concurrency` tanpa pembatalan |
| `leak-scan.yml` | `pull_request` + `push` ke `main`, manual | Uji pola PII + pemindaian laporan inspeksi tersimpan terhadap kebocoran |
| `lock-refresh.yml` | manual (`workflow_dispatch`) | Penyegaran dependensi uji: resolusi `cargo` resmi di CI → commit `Cargo.toml` + `Cargo.lock` ke branch input (D-037.4); `main` tak pernah ditulis workflow ini |
| `fmt-fix.yml` | manual (`workflow_dispatch`) | `cargo fmt --all` resmi CI → commit ke branch input (penjaga menolak `main`); perbaikan format tanpa rustfmt lokal |
| `clippy-report.yml` | manual (`workflow_dispatch`) | Clippy identik `ci.yml` → tiap galat `file:baris` menjadi anotasi GitHub (dapat dibaca lewat API); penjaga menolak `main` |

CodeQL memakai rilis stabil bawaan untuk semua bahasa. Kotlin 2.5.0 repo
saat ini ditolak oleh CodeQL stabil 2.27.6 dan nightly 20261214 (CLI
`2.27.7+202612111813`); keduanya melaporkan batas `<2.4.30`. Job Kotlin
mencoba build manual: hanya galat versi yang dikenal menghasilkan peringatan
serta melewati analisis, sedangkan galat lain tetap gagal. Job akan mencoba
lagi pada PR/push/jadwal berikutnya dan menjalankan analisis otomatis saat
CodeQL mendukung versi proyek; versi Kotlin tidak diturunkan demi pemindaian.

Semua workflow memakai pola `group: ${{ github.workflow }}-${{ github.ref }}`
(`cancel-in-progress: true` untuk CI; `false` untuk rilis dan inspeksi agar
tidak mematikan run yang sedang berjalan).

Workflow berpemicu `workflow_dispatch` hanya dapat dijalankan setelah berkasnya
ada di cabang `main` (aturan GitHub).
