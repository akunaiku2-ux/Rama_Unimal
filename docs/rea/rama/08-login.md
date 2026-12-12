# 08 — Struktur login (tantangan HTTP Basic; tanpa formulir HTML)

- Label bukti: [HASIL-INSPEKSI]
- Alat: rama-inspect 0.1.0
- Waktu: 2026-12-12T07:36:08Z (run 48947693442)
- Basis: https://rama.unimal.ac.id
- User-Agent: RamaUnimalMobile/0.1.0 (+https://github.com/akunaiku2-ux/Rama_Unimal; klien tidak resmi)

- URL login: `https://rama.unimal.ac.id/cgi/users/login`
- Tanpa kredensial: status 401 · `www-authenticate`: Basic realm="RAMA Universitas Malikussaleh" · badan 381 byte · mengandung `<form`: false
- Dengan kredensial: status 200 · URL akhir: `https://rama.unimal.ac.id/cgi/users/home` · badan 26600 byte
- Catatan: server tidak menyajikan formulir login HTML; autentikasi memakai HTTP Basic pada `/cgi/users/*`. Kebijakan klien tetap POST hanya ke `/cgi/users/login` (tidak diperlukan pada alur ini). Nilai kredensial tidak pernah dicatat.
