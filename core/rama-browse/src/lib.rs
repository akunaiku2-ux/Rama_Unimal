//! Jelajah katalog RAMA: pembangun URL kategori + parser daftar halaman.
//!
//! Aturan fase F3: **tanpa panen massal** — krate ini hanya mem-parse halaman
//! yang diminta pengguna; batas halaman dipegang pemanggil
//! (docs/ARCHITECTURE.md).
//!
//! Dasar struktur halaman [HASIL-INSPEKSI] `docs/rea/rama/03-views.md`:
//! - indeks kategori: `/view/year/`, `/view/subjects/`, `/view/divisions/`,
//!   `/view/creators/` (`/view/authors/` = 404);
//! - daftar per tahun: pola baku `/view/year/<tahun>.html`;
//! - batas tampilan server: 2000 item per halaman (tercatat di laporan).

use std::collections::HashSet;

use rama_parse::sel;
use rama_types::{BrowseEntry, ItemSummary};
use scraper::Html;
use thiserror::Error;
use url::Url;

#[derive(Debug, Error)]
pub enum Error {
    #[error("URL tidak valid: {0}")]
    Url(#[from] url::ParseError),

    #[error(transparent)]
    Parse(#[from] rama_parse::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

/// Kategori jelajah katalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Year,
    Subjects,
    Divisions,
    Creators,
}

impl Category {
    /// Segmen path kategori (tanpa `/view/`).
    pub fn segment(self) -> &'static str {
        match self {
            Category::Year => "year",
            Category::Subjects => "subjects",
            Category::Divisions => "divisions",
            Category::Creators => "creators",
        }
    }
}

/// URL indeks kategori, mis. `…/view/year/`.
pub fn category_index_url(base: &str, category: Category) -> Result<String> {
    let mut url = Url::parse(base)?;
    url.set_path(&format!("/view/{}/", category.segment()));
    url.set_query(None);
    Ok(url.into())
}

/// URL daftar karya per tahun — pola baku `.html` [HASIL-INSPEKSI 03-views].
pub fn year_items_url(base: &str, year: i32) -> Result<String> {
    let mut url = Url::parse(base)?;
    url.set_path(&format!("/view/year/{year}.html"));
    url.set_query(None);
    Ok(url.into())
}

/// Nomor eprint dari href `/id/eprint/<n>`; `None` bila bukan pola itu.
pub fn eprint_id_from_href(href: &str) -> Option<String> {
    let (_, rest) = href.split_once("/id/eprint/")?;
    let end = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    if end == 0 {
        return None;
    }
    Some(rest[..end].to_string())
}

/// Jumlah dari pola `(n)` pada teks; 0 bila tidak ada.
///
/// Format label daftar tahun `2026 (3264)` = [HIPOTESIS] pola EPrints;
/// parser tetap aman bila kurung tidak ada.
pub fn extract_count(text: &str) -> u32 {
    for (idx, _) in text.match_indices('(') {
        let rest = &text[idx + 1..];
        let Some(end) = rest.find(')') else {
            continue;
        };
        let inner = &rest[..end];
        if inner.is_empty() || !inner.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        if let Ok(n) = inner.parse::<u32>() {
            return n;
        }
    }
    0
}

/// Entri kategori dari halaman indeks (mis. daftar tahun): label + jumlah.
///
/// Mengambil dari elemen `li` agar jumlah di luar tautan ikut terbaca;
/// duplikat (li bersarang) dibuang berdasarkan href.
pub fn parse_category_list(doc: &Html, category: Category) -> Result<Vec<BrowseEntry>> {
    let pattern = format!("li a[href*=\"/view/{}/\"]", category.segment());
    let link_sel = sel(&pattern)?;
    let li_sel = sel("li")?;

    let mut out: Vec<BrowseEntry> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for li in doc.select(&li_sel) {
        let mut links = li.select(&link_sel);
        let Some(first) = links.next() else {
            continue;
        };
        let href = first.value().attr("href").unwrap_or_default().to_string();
        if href.is_empty() || !seen.insert(href.clone()) {
            continue;
        }
        let label = rama_parse::clip(&first.text().collect::<String>(), 80);
        if label.is_empty() {
            continue;
        }
        let count = extract_count(&li.text().collect::<String>());
        out.push(BrowseEntry { label, count, href });
    }
    Ok(out)
}

/// Daftar karya dari halaman hasil/halaman daftar: tautan `/id/eprint/<n>`.
///
/// Penulis/tahun tidak diekstrak pada F3 — struktur teksnya tidak tercatat
/// dalam sanitasi laporan F1; diisi kosong sampai pemaduan fixture di F4/F5
/// (lihat docs/LIMITATIONS.md).
pub fn parse_eprint_list(doc: &Html, limit: usize) -> Result<Vec<ItemSummary>> {
    let pattern = "a[href*=\"/id/eprint/\"]";
    let link_sel = sel(pattern)?;

    let mut out: Vec<ItemSummary> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for element in doc.select(&link_sel) {
        let href = element.value().attr("href").unwrap_or_default();
        let Some(id) = eprint_id_from_href(href) else {
            continue;
        };
        if !seen.insert(id.clone()) {
            continue;
        }
        let title = rama_parse::clip(&element.text().collect::<String>(), 300);
        if title.is_empty() {
            continue;
        }
        out.push(ItemSummary {
            id,
            title,
            authors: Vec::new(),
            year: None,
            subject: None,
        });
        if out.len() >= limit {
            break;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    const INDEKS_TAHUN: &str = r#"<!DOCTYPE html>
<html><head><title>Browse by Year - RAMA</title></head><body>
<ul>
  <li><a href="/view/year/2026.html">2026</a> (3264)</li>
  <li><a href="/view/year/2025.html">2025</a> (2891)</li>
  <li><a href="/view/year/2024.html">2024</a></li>
  <li>Bukan kategori <a href="/view/year/2023.html">2023</a> (10)</li>
</ul>
<ul><li><ul><li><a href="/view/year/2026.html">2026</a> (3264)</li></ul></li></ul>
</body></html>"#;

    const HALAMAN_HASIL: &str = r#"<!DOCTYPE html>
<html><head><title>Hasil</title></head><body>
<ol>
  <li><a href="/id/eprint/110">Judul Karya Satu</a></li>
  <li><a href="/id/eprint/111?q=1">Judul Karya Dua</a></li>
  <li><a href="/id/eprint/110">Judul Karya Satu (duplikat)</a></li>
  <li><a href="/id/eprint/abc">Tautan bukan angka</a></li>
  <li><a href="/id/eprint/112"></a></li>
  <li><a href="https://contoh.test/id/eprint/113">Karya Luar</a></li>
</ol>
</body></html>"#;

    fn parse(html: &str) -> Html {
        Html::parse_document(html)
    }

    #[test]
    fn url_kategori_dan_tahun() {
        assert_eq!(
            category_index_url("https://rama.unimal.ac.id", Category::Year).unwrap(),
            "https://rama.unimal.ac.id/view/year/"
        );
        assert_eq!(
            category_index_url("https://rama.unimal.ac.id", Category::Creators).unwrap(),
            "https://rama.unimal.ac.id/view/creators/"
        );
        assert_eq!(
            year_items_url("https://rama.unimal.ac.id", 2026).unwrap(),
            "https://rama.unimal.ac.id/view/year/2026.html"
        );
        assert!(category_index_url("bukan-url", Category::Year).is_err());
    }

    #[test]
    fn eprint_id_dari_href() {
        assert_eq!(
            eprint_id_from_href("/id/eprint/110").as_deref(),
            Some("110")
        );
        assert_eq!(
            eprint_id_from_href("/id/eprint/111?x=1").as_deref(),
            Some("111")
        );
        assert_eq!(
            eprint_id_from_href("https://contoh.test/id/eprint/113").as_deref(),
            Some("113")
        );
        assert_eq!(eprint_id_from_href("/id/eprint/abc"), None);
        assert_eq!(eprint_id_from_href("/id/eprint/"), None);
        assert_eq!(eprint_id_from_href("/view/year/"), None);
    }

    #[test]
    fn extract_count_pola_kurung() {
        assert_eq!(extract_count("2026 (3264)"), 3264);
        assert_eq!(extract_count("tanpa jumlah"), 0);
        assert_eq!(extract_count("(abc)"), 0);
        assert_eq!(extract_count("()"), 0);
    }

    #[test]
    fn parse_kategori_dedup_danjumlah() {
        let doc = parse(INDEKS_TAHUN);
        let entries = parse_category_list(&doc, Category::Year).unwrap();
        let hrefs: Vec<&str> = entries.iter().map(|e| e.href.as_str()).collect();
        // duplikat li bersarang dibuang; href non-tahun tak ikut
        assert_eq!(hrefs.len(), 4, "hrefs: {hrefs:?}");
        assert_eq!(entries[0].label, "2026");
        assert_eq!(entries[0].count, 3264);
        assert_eq!(entries[2].count, 0, "tanpa kurung = 0");
        assert_eq!(entries[3].label, "2023");
        assert_eq!(entries[3].count, 10);

        let doc_subjek = parse("<html><body></body></html>");
        assert!(parse_category_list(&doc_subjek, Category::Subjects)
            .unwrap()
            .is_empty());
    }

    #[test]
    fn parse_eprint_dedup_limit_dan_skip() {
        let doc = parse(HALAMAN_HASIL);
        let items = parse_eprint_list(&doc, 10).unwrap();
        let ids: Vec<&str> = items.iter().map(|i| i.id.as_str()).collect();
        // 110 (duplikat dibuang), 111, 113; "abc" dan judul-kosong dilewati
        assert_eq!(ids, vec!["110", "111", "113"]);
        assert_eq!(items[0].title, "Judul Karya Satu");
        assert!(items[0].authors.is_empty());
        assert_eq!(items[0].year, None);

        let dibatasi = parse_eprint_list(&doc, 1).unwrap();
        assert_eq!(dibatasi.len(), 1);
        assert_eq!(dibatasi[0].id, "110");

        let kosong = parse("<html><body><p>tidak ada</p></body></html>");
        assert!(parse_eprint_list(&kosong, 5).unwrap().is_empty());
    }
}
