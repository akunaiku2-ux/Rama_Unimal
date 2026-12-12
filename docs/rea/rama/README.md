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
3. **`robots.txt`**: jalur `/cgi/` memang dilarang robots, tetapi pemilik
   memberi izin inspeksi F1 — keputusan tercatat di `docs/DECISION_LOG.md`
   **D-014** (2026-12-12). Yang tetap berlaku: jarak ≥1,1 detik antar-
   permintaan, GET/HEAD saja, User-Agent resmi, dan tanpa crawl massal.
4. Metode: lewat workflow manual `inspect-public.yml` / `inspect-auth.yml`,
   bukan dari mesin agen (lingkungan agen tidak dapat mencapai server).

Fase F0 selesai (tag `gate-f0`). **Laporan inspeksi publik F1 sudah ada**
di direktori ini — dihasilkan run CI **48935103833** (2026-12-12, 42/60
permintaan, lolos gerbang PII di CI dan verifikasi ulang lokal). Sisi
autentikasi menyusul setelah secret owner terpasang (STATUS.md —
pertanyaan terbuka #5).
