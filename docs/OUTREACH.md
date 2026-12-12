# Template komunikasi ke pengelola RAMA

Aplikasi **RAMA UNIMAL** adalah *klien tidak resmi*. Aplikasi ini tidak berafiliasi
dengan Universitas Malikussaleh atau pengelola RAMA
(<https://rama.unimal.ac.id/>) kecuali ada persetujuan tertulis.

Template di bawah ini disediakan agar pemilik repo dapat **memberi tahu** pengelola
RAMA tentang keberadaan aplikasi ini. Mengirim pesan ini adalah keputusan pemilik
repo; agen tidak mengirim pesan apa pun ke pihak ketiga.

## Prinsip yang dipegang aplikasi

- Hanya membaca data lewat antarmuka resmi RAMA (halaman publik, ekspor JSON,
  BibTeX, OAI-PMH, Atom/RSS).
- Setelah masuk, aplikasi hanya melakukan permintaan `GET`/`HEAD`. Satu-satunya
  `POST` adalah formulir login. Aplikasi tidak dapat membuat, mengubah, atau
  menghapus deposit.
- Berkas terbatas hanya dapat diunduh dengan sesi login sah milik pengguna sendiri.
- Tidak ada crawling massal; setiap permintaan dibatasi lajunya dan memakai cache.
- Agen pengguna jujur memuat nama aplikasi dan URL repo.
- Tidak memakai logo atau merek universitas.

## Template pesan

**Subjek: Pemberitahuan klien Android tidak resmi untuk RAMA (RAMA Unimal Mobile)**

> Yth. Pengelola RAMA (Repositori Akademik Multidisiplin Universitas Malikussaleh),
>
> Kami ingin memberi tahu bahwa telah dikembangkan sebuah aplikasi Android tidak
> resmi untuk mengakses RAMA, bernama **RAMA UNIMAL**.
>
> Ringkasan:
>
> - Klien **tidak resmi** dan tidak berafiliasi dengan universitas maupun pengelola RAMA.
> - Kode sumber terbuka: `<URL_REPO>`
> - Aplikasi hanya **membaca** data melalui antarmuka yang sudah tersedia
>   (halaman publik, ekspor JSON/BibTeX, OAI-PMH, Atom/RSS).
> - Untuk akun pengguna, aplikasi hanya melakukan login dan permintaan baca
>   (`GET`/`HEAD`); tidak ada fitur untuk membuat atau mengubah deposit.
> - Berkas yang dibatasi untuk pengguna terdaftar tetap hanya dapat diakses
>   setelah login dengan akun masing-masing pengguna.
> - Laju permintaan dibatasi (maksimal dua koneksi bersamaan, dengan jeda dan
>   cache), dan aplikasi melakukan sinkronisasi hanya atas tindakan pengguna.
> - Ag pengguna agen klien: `RamaUnimalMobile/<versi> (+<URL_REPO>; klien tidak resmi)`.
>
> Apabila pihak Bapak/Ibu berkeberatan dengan keberadaan aplikasi ini, atau ingin
> kami menyesuaikan laju permintaan / penggunaan tertentu, silakan hubungi kami
> melalui kontak di repositori. Kami akan menyesuaikan secepatnya.
>
> Hormat kami,
> `<Nama>`

## Hal yang perlu ditanyakan (bila pemilik ingin kepastian)

1. Apakah penggunaan antarmuka OAI-PMH untuk penelusuran diperbolehkan dengan laju
   yang dipakai aplikasi?
2. Apakah ada batas laju resmi yang harus dipatuhi?
3. Apakah pengelola berkenan memberi persetujuan tertulis atas penyebutan RAMA di
   aplikasi dan di deskripsinya?
