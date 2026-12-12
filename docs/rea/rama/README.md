# Laporan inspeksi RAMA

Direktori ini menampung hasil **fase F1**: inspeksi baca-saja terhadap
https://rama.unimal.ac.id/.

Aturan untuk setiap berkas di sini:

1. **Sanitasi lebih dulu, lalu gerbang PII.** Tidak ada nama pengguna, kata
   sandi, cookie, sesi, alamat surel pribadi, atau isi tangkapan layar mentah
   yang boleh masuk. Laporan terautentikasi terbatas pada **struktur** saja
   (nama field, hierarki halaman) — bukan nilai.
2. **Label bukti** wajib di setiap pernyataan teknis (lihat README tingkat
   repo).
3. **Kepatuhan `robots.txt`**: jalur `/cgi/` dilarang robots. Sebelum
   menginspeksi jalur tersebut, keputusan pemilik tercatat di
   `docs/DECISION_LOG.md` (lihat STATUS.md — pertanyaan terbuka).
4. Metode: lewat workflow manual `inspect-public.yml` / `inspect-auth.yml`,
   bukan dari mesin agen (lingkungan agen tidak dapat mencapai server).

Belum ada laporan pada fase F0.
