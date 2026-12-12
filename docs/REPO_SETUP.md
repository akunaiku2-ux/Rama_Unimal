# Langkah yang harus dilakukan pemilik repo

Sebagian pengaturan GitHub **hanya bisa dilakukan oleh pemilik repo** (akun
integrasi agen tidak memiliki izinnya). Dokumen ini adalah daftar periksa satu
per satu. Setiap langkah menyebut alasan dan cara memeriksa bahwa langkah itu
sudah selesai.

> Status terkini dari tiap langkah dicatat di [STATUS.md](STATUS.md).

## 1. Ganti kata sandi akun RAMA yang pernah dibagikan lewat percakapan

**Wajib, segera.** Bila sebuah kata sandi akun RAMA pernah dituliskan di
percakapan agen, chat, atau tempat lain di luar pengelola kata sandi, anggap kata
sandi itu sudah terpapar.

1. Masuk ke RAMA dan ganti kata sandi akun tersebut.
2. Mulai sekarang, kredensial uji hanya boleh hadir sebagai GitHub Secrets
   (langkah 5 di bawah), bukan di pesan, berkas, atau log.

Agen tidak menyimpan dan tidak memakai kredensial yang muncul di percakapan.

## 2. Lindungi cabang `main`

Pengaturan repo → *Rulesets* → *New branch ruleset* → target `main`:

| Aturan | Nilai yang disarankan |
| --- | --- |
| Require a pull request before merging | aktif; *Required approvals*: 1 |
| Require review from Code Owners | aktif |
| Require status checks to pass | aktif; pilih `rust / fmt + clippy + test`, `rust / supply-chain (deny + audit)`, `android / APK debug`, `apk / verifikasi` |
| Require branches to be up to date before merging | aktif |
| Block force pushes | aktif |
| Do not allow bypassing the above settings | pilih *Deactivate for bypass actors* bila ingin aturan berlaku juga untuk admin |

`CODEOWNERS` di repo ini mewajibkan review pemilik untuk perubahan pada
`tools/rama-inspect/**`, `.github/workflows/**`, dan `scripts/leak-scan/**`.

## 3. Aktifkan perlindungan bawaan GitHub

Pengaturan repo → *Code security and anti-analysis*:

- [ ] *Secret scanning* dan *Push protection* → **Enabled**.
- [ ] *Dependabot alerts*, *Dependabot security updates*, dan *Version updates* → **Enabled**
  (berkas `.github/dependabot.yml` sudah tersedia di repo).
- [ ] *Code scanning* → **Default setup** (bila tersedia), atau jalankan workflow `codeql.yml`.

## 4. Environment `rama-inspect`

Environment ini menjadi satu-satunya tempat kredensial uji RAMA dibaca oleh
GitHub Actions, sehingga tidak ada workflow dari cabang sembarangan yang dapat
memakainya.

Pengaturan repo → *Environments* → `rama-inspect`:

1. *Deployment protection rules* → **Required reviewers** → tambahkan pemilik repo
   ( reviewer wajib menyetujui setiap kali `inspect-auth.yml` atau `leak-scan.yml` dijalankan).
2. *Deployment branches and tags* → *Selected branches and tags* → tambahkan `main`.
3. *Environment secrets* → tambahkan dua secret berikut (nilainya tidak boleh
   ditulis di mana pun selain formulir ini):

   | Nama secret | Isi |
   | --- | --- |
   | `RAMA_TEST_USER` | nama pengguna akun uji RAMA milik pemilik |
   | `RAMA_TEST_PASS` | kata sandi akun uji RAMA milik pemilik |

**Batasan yang harus diketahui:** token integrasi yang dipakai agen tidak memiliki
izin `secrets` (API membalas `403 Resource not accessible by integration`).
Karena itu agen **tidak dapat** membuat atau mengubah secret maupun aturan
environment; dua langkah di atas harus dilakukan pemilik lewat antarmuka GitHub.

Selama environment belum punya *required reviewer*, jangan letakkan secret di
level repo (repo-level), karena workflow apa pun dari cabang mana pun yang bisa
dijalankan oleh kolaborator akan dapat membacanya.

## 5. Izin GitHub Actions untuk alat otomatisasi

Bila pemilik memakai token akses khusus untuk agen/otomatisasi, token itu perlu:

- izin *Contents: Read and write* (commit ke cabang kerja),
- izin *Workflows: Read and write* (menyunting berkas di `.github/workflows/`),
- izin *Pull requests: Read and write* (membuka PR).

Izin *Secrets*, *Environments*, dan *Administration* **tidak** diberikan.

## 6. Kunci penanda tangan rilis

Lihat [SIGNING_SETUP.md](SIGNING_SETUP.md). Sebelum kunci rilis tersedia, CI tetap
menerbitkan APK yang ditandai kunci sementara dengan label **TIDAK UNTUK PEMBARUAN**.

## 7. Verifikasi di perangkat nyata

Sebagian perilaku (RAM puncak, cold start, jank, dan pembaca PDF di berbagai HP)
tidak dapat diukur di CI. Ikuti [DEVICE_TEST_PLAN.md](DEVICE_TEST_PLAN.md) dan
laporkan hasilnya lewat issue berlabel `device-test`.

## Cara memeriksa semuanya

```text
Pengaturan repo
├── Rulesets            → main terlindungi (langkah 2)
├── Code security       → secret scanning, Dependabot, CodeQL aktif (langkah 3)
├── Environments
│   └── rama-inspect    → reviewer wajib + hanya main + 2 secret (langkah 4)
└── Actions
    └── Secrets         → 4 secret penanda tangan (langkah 6, SIGNING_SETUP.md)
```
