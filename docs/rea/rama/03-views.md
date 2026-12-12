# 03 — View katalog (divisions/year/subjects/authors)

- Label bukti: [HASIL-INSPEKSI]
- Alat: rama-inspect 0.1.0
- Waktu: 2026-12-12T05:14:37Z (run 48935103833)
- Basis: https://rama.unimal.ac.id
- User-Agent: RamaUnimalMobile/0.1.0 (+https://github.com/akunaiku2-ux/Rama_Unimal; klien tidak resmi)

## `/view/divisions/`

- Status: 200 · URL akhir: `https://rama.unimal.ac.id/view/divisions/`
- Judul dokumen: Browse by Division and Year - RAMA Universitas Malikussaleh
- Judul bagian pertama: Latest Collections
- Tautan item `/id/eprint/`: 1
- Tautan sub-kategori terdeteksi: 1
- Diagnostik badan: panjang 13197 · mengandung "Please select": true · mengandung pola "view/divisions/20": false

## `/view/year/`

- Status: 200 · URL akhir: `https://rama.unimal.ac.id/view/year/`
- Judul dokumen: Browse by Year - RAMA Universitas Malikussaleh
- Judul bagian pertama: Latest Collections
- Tautan item `/id/eprint/`: 1
- Tautan sub-kategori terdeteksi: 1
- Diagnostik badan: panjang 10840 · mengandung "Please select": true · mengandung pola "view/year/20": false

## `/view/subjects/`

- Status: 200 · URL akhir: `https://rama.unimal.ac.id/view/subjects/`
- Judul dokumen: Browse by Subject - RAMA Universitas Malikussaleh
- Judul bagian pertama: Latest Collections
- Tautan item `/id/eprint/`: 1
- Tautan sub-kategori terdeteksi: 1
- Diagnostik badan: panjang 21291 · mengandung "Please select": true · mengandung pola "view/subjects/20": false

## `/view/authors`

- Status: 404 · URL akhir: `https://rama.unimal.ac.id/view/authors/`
- Judul dokumen: 404 File not Found - RAMA Universitas Malikussaleh
- Judul bagian pertama: Latest Collections
- Tautan item `/id/eprint/`: 1
- Tautan sub-kategori terdeteksi: 0
- Diagnostik badan: panjang 9195 · mengandung "Please select": false · mengandung pola "view/authors/20": false

## `/view/creators/`

- Status: 200 · URL akhir: `https://rama.unimal.ac.id/view/creators/`
- Judul dokumen: Browse by Author - RAMA Universitas Malikussaleh
- Judul bagian pertama: A...
- Tautan item `/id/eprint/`: 1
- Tautan sub-kategori terdeteksi: 1
- Diagnostik badan: panjang 188976 · mengandung "Please select": false · mengandung pola "view/creators/20": false

## Detail tahun (pola baku `/view/year/<tahun>.html`)

### https://rama.unimal.ac.id/view/year/2026.html

- Status: 200 · Judul dokumen: Items where Year is 2026 - RAMA Universitas Malikussaleh
- Panjang badan: 11117
- Jumlah tautan item: 1
- Mengandung `search_offset`: false
- Konteks pola "2000": `tr> </table> </form>The number of items (2001) for this view has exceeded system limits (2000). The system administrator either needs to increase "max_items" or apply additional f…`

### https://rama.unimal.ac.id/view/year/2025.html

- Status: 200 · Judul dokumen: Items where Year is 2025 - RAMA Universitas Malikussaleh
- Panjang badan: 11117
- Jumlah tautan item: 1
- Mengandung `search_offset`: false
- Konteks pola "2000": `tr> </table> </form>The number of items (2001) for this view has exceeded system limits (2000). The system administrator either needs to increase "max_items" or apply additional f…`

## Skrip pada cangkang index

- tidak ada `<script src>` terdeteksi

## Kandidat endpoint browse (dari skrip cangkang)

### `/cgi/register`

- Status: 200 · URL akhir: `https://rama.unimal.ac.id/cgi/register` · Panjang: 13361
- HTML · judul: Create Account - RAMA Universitas Malikussaleh

### `/cgi/latest_tool`

- Status: 200 · URL akhir: `https://rama.unimal.ac.id/cgi/latest_tool` · Panjang: 31970
- HTML · judul: Latest 20 Additions to RAMA Universitas Malikussaleh - RAMA Universitas Malikussaleh

## Detail sub-halaman (jumlah entri + indikator batas)
