# Audit menyeluruh repositori

- **Tanggal:** 2026-12-18 (UTC)
- **Branch audit:** audit/comprehensive-hardening
- **Basis:** branch fix/security-download-hardening, commit 754f91b481ceea4d4114d4ff6deb6294225a6459 (PR #102).
- **Status:** perbaikan di bawah sudah ditulis ke branch audit; seluruhnya masih **menunggu CI branch audit**. Tidak ada perubahan langsung ke main.
- **Metode:** inspeksi statis jalur kritis, pembacaan manifest dan workflow, penelusuran pola di seluruh sumber Kotlin, serta pemeriksaan uji dan bukti CI yang tersedia. Ini bukan pembuktian formal, fuzzing, pentest eksternal, atau uji perangkat.

## Ringkasan eksekutif

Audit menemukan beberapa kelemahan implementasi yang nyata: pembatalan coroutine tertelan sebagai galat biasa, pengalihan POST dapat mengulang permintaan login ke path lain, validasi rentang unduhan tidak memastikan seluruh sisa berkas diterima, parser mempertahankan nilai input tersembunyi, generator BibTeX tidak meng-escape perintah TeX, dan penyimpanan JSON menggunakan satu nama file sementara untuk semua penulisan item yang sama. Ada pula kesalahan batas nol pada sejumlah fungsi parser dan kelemahan pemetaan versi rilis.

Perbaikan untuk temuan-temuan tersebut sudah diterapkan pada branch audit dan dilengkapi pengujian regresi. Statusnya belum boleh disebut lulus sebelum workflow pada PR audit selesai.

## Ruang lingkup

Pemeriksaan mendalam mencakup:

- Rust core: HTTP, unduhan, parsing, browse, search, autentikasi, account, penyimpanan, sitasi, dan FFI.
- Alat inspeksi/sanitasi dan skrip CI/Python.
- Android: alur coroutine pada layar akun, jelajah, beranda, detail, pencarian, pembaca PDF, navigasi, penyimpanan lokal, dan jembatan UniFFI.
- Workflow CI, CodeQL, pemindaian kebocoran, dan workflow rilis.
- Manifest Android, konfigurasi jaringan, versi dependensi, Cargo workspace, dan dokumentasi keamanan.

Pemeriksaan ini tidak berarti setiap baris setiap berkas telah diverifikasi secara matematis. Fokus mendalam diberikan pada jalur jaringan, input eksternal, autentikasi, file, lifecycle UI, dan rantai rilis.

## Temuan yang diperbaiki pada branch audit

| ID | Tingkat | Temuan | Perbaikan |
| --- | --- | --- | --- |
| A-01 | Sedang | Beberapa coroutine Compose menangkap CancellationException melalui catch Exception/Throwable. Navigasi atau pembatalan dapat diperlakukan sebagai kegagalan operasi. | CancellationException kini diteruskan kembali; penanganan LinkageError dipisahkan dari Exception. |
| A-02 | Sedang | Klien HTTP dapat mengikuti redirect same-origin untuk POST. Redirect 307/308 dapat mengulang permintaan login dan header autentikasi ke path lain meskipun metode POST dibatasi. | Redirect otomatis hanya dipakai untuk GET/HEAD; ditambah uji integrasi 307. |
| A-03 | Sedang | Respons 206 sebelumnya hanya diperiksa titik awal Content-Range. Rentang yang tidak mencapai akhir objek atau panjang badan yang tidak cocok dapat dianggap selesai. | Validasi kini mensyaratkan rentang lengkap sampai total byte, Content-Length yang cocok bila tersedia, dan jumlah byte aktual yang tepat. Respons invalid membatalkan byte respons tersebut dari berkas .part. |
| A-04 | Sedang | Renderer laporan inspeksi sebelumnya dapat mencetak nilai input hidden dan URL permintaan GET lengkap yang mungkin membawa token CSRF atau penanda sesi. Parser inti kini tidak menyimpan nilai; alat inspeksi mempertahankan nilai hidden hanya untuk replay GET, sedangkan laporan memakai URL tersanitasi tanpa query dan tidak mencetak nilai field. | Nilai hidden hanya dipakai sementara untuk mereproduksi form; field dan URL laporan disanitasi dengan safe_url sehingga query, fragment, dan userinfo tidak keluar. |
| A-05 | Sedang | Generator BibTeX hanya membuang kurung kurawal; karakter TeX seperti backslash, persen, dolar, ampersand, underscore, dan caret belum diamankan. | Karakter khusus TeX di-escape; ditambahkan regresi terhadap payload perintah LaTeX. |
| A-06 | Rendah | Semua penulisan item yang sama menggunakan nama .tmp tetap; dua save bersamaan dapat saling menimpa file sementara. | Nama sementara unik per proses dan operasi, dibuka dengan create_new, di-sync, lalu di-rename; cleanup hanya menghapus file yang dibuat operasi itu. |
| A-07 | Rendah | Sejumlah fungsi parser mengembalikan satu hasil ketika limit = 0; clip juga menghasilkan elipsis untuk batas nol. | Batas nol kini berarti keluaran kosong; perkalian limit memakai saturating_mul; ditambah uji regresi. |
| A-08 | Sedang | Formula versionCode X*10000 + Y*100 + Z memungkinkan tabrakan ketika minor/patch di atas 99 dan dapat overflow; workflow juga tidak memastikan tag berasal dari main. | Parser SemVer memvalidasi komponen, batas integer, dan versionCode positif; workflow menolak tag yang commit-nya bukan leluhur main. Self-test dijalankan pada CI. |
| A-09 | Sedang | PdfRenderer dipakai pada jalur IO tetapi ditutup dari lifecycle Compose; akses bersamaan berpotensi terjadi ketika layar ditutup saat render. | Getter pageCount, render, dan close kini diserialisasi dengan monitor objek. Perilaku tetap perlu diuji pada perangkat. |

## Temuan yang masih terbuka

1. **Batas ukuran respons dan unduhan belum ditetapkan.** Pembacaan respons teks dan unduhan bertahap belum mempunyai batas ukuran maksimum yang eksplisit. Batas harus ditentukan berdasarkan kebutuhan dokumen akademik agar tidak menimbulkan konsumsi memori atau ruang penyimpanan yang tidak terkendali.
2. **Retry-After hanya membaca delta-seconds.** Format HTTP-date yang juga diizinkan protokol belum diproses; fallback backoff tetap berjalan, tetapi tidak selalu mengikuti waktu server secara tepat.
3. **CodeQL Kotlin belum menganalisis sumber Kotlin.** Build manual Kotlin berhasil, tetapi langkah analisis dilewati karena versi Kotlin proyek tidak didukung oleh konfigurasi CodeQL saat ini. Status job success tidak boleh ditafsirkan sebagai cakupan analisis Kotlin.
4. **Pemeriksaan ktlint/detekt bersifat advisory.** Workflow memakai continue-on-error dan pipeline anotasi yang tidak menjadikan temuan sebagai gerbang gagal. Biner alat diunduh saat workflow berjalan dan belum seluruhnya diverifikasi terhadap checksum tepercaya yang dipatok.
5. **Toolchain Rust masih memakai channel stable bergerak.** Cargo.lock mengunci dependensi, tetapi rust-toolchain.toml belum mematok versi compiler persis sehingga build tidak sepenuhnya reproduktif lintas waktu.
6. **Validasi perangkat belum dilakukan.** Tidak ada klaim tentang kestabilan gesture PDF, konsumsi memori, baterai, rotasi, atau kompatibilitas perangkat. Fuzzing parser dan pentest eksternal juga belum dilakukan.
7. **Login live belum diverifikasi.** Uji dengan kredensial nyata tidak dijalankan oleh audit ini; validasi autentikasi live tetap memerlukan akun uji dan persetujuan pemilik.
8. **Dokumen lokal tidak dienkripsi aplikasi.** Berkas tersimpan berada di sandbox privat aplikasi dan backup dinonaktifkan, tetapi isi file tidak dienkripsi dengan kunci aplikasi. Ini merupakan keputusan produk/privasi yang perlu dipertimbangkan sebelum menyimpan dokumen sensitif.
9. **Workflow rilis belum diuji dengan tag produksi setelah perubahan.** Self-test pemetaan versi masuk ke CI; pemeriksaan leluhur main baru akan teruji ketika workflow rilis dijalankan pada tag yang sah atau uji dispatch yang sesuai.

## Bukti CI yang menjadi baseline

PR #102 adalah perubahan keamanan sebelumnya yang menjadi basis branch audit:

- [CI PR #102 — run 50218886321](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/50218886321): success untuk supply-chain, Rust fmt/Clippy/test, APK debug, verifikasi APK debug, dan laporan. Build APK release serta verifikasi release dilewati pada konteks pull request.
- [CodeQL PR #102 — run 50218886392](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/50218886392): job Rust, Python, dan Actions success; kompilasi manual Kotlin success, tetapi langkah analisis Kotlin dilewati.
- [PII/leak scan PR #102 — run 50218886357](https://github.com/akunaiku2-ux/Rama_Unimal/actions/runs/50218886357): success.

Bukti di atas hanya memvalidasi basis PR #102, bukan perubahan pada branch audit ini. Status perubahan audit baru akan ditentukan oleh CI PR audit.

## Kesimpulan dan batas klaim

Tidak ada dasar untuk menyatakan repositori bebas dari seluruh kerentanan. Temuan A-01 sampai A-09 telah diperbaiki pada branch audit, tetapi belum diverifikasi oleh CI. Temuan terbuka di atas harus tetap terlihat agar pekerjaan lanjutan tidak keliru dianggap selesai. PR audit dibuat bertumpuk di atas PR #102 agar perubahan keamanan sebelumnya ditinjau dan digabung terlebih dahulu; tidak ada merge otomatis ke main.
