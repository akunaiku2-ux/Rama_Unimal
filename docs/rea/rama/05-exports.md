# 05 — Ekspor data (JSON, BibTeX, EP3, EndNote, Atom, RSS)

- Label bukti: [HASIL-INSPEKSI]
- Alat: rama-inspect 0.1.0
- Waktu: 2026-12-12T05:14:37Z (run 48935103833)
- Basis: https://rama.unimal.ac.id
- User-Agent: RamaUnimalMobile/0.1.0 (+https://github.com/akunaiku2-ux/Rama_Unimal; klien tidak resmi)

Tautan ekspor pada https://rama.unimal.ac.id/id/eprint/1/:

- tidak ditemukan tautan `export` pada halaman item

### Feed `https://rama.unimal.ac.id/cgi/latest_tool?output=RSS2`

- Status: 200 · Tipe: application/rss+xml; charset=utf-8
- Cuplikan:
```
  <?xml version="1.0" encoding="utf-8" ?>
  <rss version="2.0" xmlns:content="http://purl.org/rss/1.0/modules/content/" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:media="http://search.yahoo.com/mr…
  <channel>
  <title>RAMA Universitas Malikussaleh: No conditions. Results ordered -Date Deposited. </title>
  <link>https://rama.unimal.ac.id/</link>
  <atom:link xmlns:atom="http://www.w3.org/2005/Atom" type="application/rss+xml" href="https://rama.unimal.ac.id/cgi/latest_tool?output=RSS2" rel="self"></atom:l…
```

### Feed `https://rama.unimal.ac.id/cgi/latest_tool?output=Atom`

- Status: 200 · Tipe: application/atom+xml;charset=utf-8
- Cuplikan:
```
  <?xml version="1.0" encoding="utf-8" ?>
  <feed
  xmlns="http://www.w3.org/2005/Atom"
  xmlns:opensearch="http://a9.com/-/spec/opensearch/1.1/"
  xmlns:xhtml="http://www.w3.org/1999/xhtml"
  xmlns:sword="http://purl.org/net/sword/"
```

### Feed `https://rama.unimal.ac.id/cgi/export/repository/RDFXML/devel.rdf`

- Status: 200 · Tipe: application/rdf+xml
- Cuplikan:
```
  <?xml version='1.0' encoding='UTF-8'?>
  <!DOCTYPE rdf:RDF [
  <!ENTITY geo 'http://www.w3.org/2003/01/geo/wgs84_pos#'>
  <!ENTITY dc 'http://purl.org/dc/elements/1.1/'>
  <!ENTITY event 'http://purl.org/NET/c4dm/event.owl#'>
  <!ENTITY epid 'https://rama.unimal.ac.id/id/'>
```

## Cadangan pola baku EPrints untuk item 1

### `https://rama.unimal.ac.id/cgi/export/1/json/1.json`

- Status: 404 · Tipe: text/html; charset=utf-8

### `https://rama.unimal.ac.id/cgi/export/1/bibtex/1.bibtex`

- Status: 404 · Tipe: text/html; charset=utf-8

### `https://rama.unimal.ac.id/cgi/export/1/xml/1.xml`

- Status: 404 · Tipe: text/html; charset=utf-8

### `https://rama.unimal.ac.id/cgi/export/1/endnote/1.endnote`

- Status: 404 · Tipe: text/html; charset=utf-8
