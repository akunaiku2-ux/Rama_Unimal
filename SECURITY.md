# Kebijakan keamanan

## Melaporkan kerentanan

Jangan membuka issue publik untuk kerentanan keamanan. Gunakan tombol
**Report a vulnerability** di tab *Security* repositori ini (Private vulnerability
reporting) agar laporan hanya terlihat oleh pemilik repo.

Sertakan deskripsi, langkah mereproduksi, dan dampak yang diperkirakan. Pemilik repo
akan merespons secepatnya.

## Apa yang perlu dilaporkan

- Kebocoran kredensial, cookie sesi, atau data pribadi ke log, artefak, atau APK.
- Permintaan `POST`/`PUT`/`DELETE` ke RAMA selain formulir login.
- Kemampuan mengambil berkas terbatas tanpa sesi login yang sah.
- Penggunaan WebView, telemetri, iklan, atau pengiriman data ke pihak ketiga.
- Lintasan eksekusi kode arbitrer lewat workflow dari fork atau PR pihak ketiga.
- Kerentanan dependensi yang belum ditangani (`cargo audit`, Dependabot).

## Jangkauan

Aplikasi RAMA UNIMAL adalah klien tidak resmi untuk RAMA
(<https://rama.unimal.ac.id/>). Masalah pada layanan RAMA itu sendiri harus
dilaporkan ke pengelola RAMA, bukan ke repositori ini.

## Jaminan yang diberikan aplikasi

| Jaminan | Cara diperiksa |
| --- | --- |
| Akses RAMA hanya baca (`GET`/`HEAD`) ditambah satu `POST` login | Uji unit allowlist metode di `rama-http`; audit di `docs/SECURITY_AUDIT.md` |
| Tanpa WebView | Pemindaian APK di `scripts/ci/apk_verify.py`; uji kepatuhan grafik dependensi |
| Lalu lintas hanya HTTPS | `network_security_config.xml` (`cleartextTrafficPermitted="false"`) |
| `allowBackup="false"` | `AndroidManifest.xml` |
| Tanpa telemetri dan iklan | Grafik dependensi hanya berisi AndroidX, Kotlin, JNA, dan UniFFI |
| Cookie sesi dan kredensial disimpan terenkripsi | Implementasi `SecureStore` dengan Android Keystore |

Hasil audit akan ada di [docs/SECURITY_AUDIT.md](docs/SECURITY_AUDIT.md) setelah fase F7; dokumen itu belum ada — lihat [docs/LIMITATIONS.md](docs/LIMITATIONS.md).
