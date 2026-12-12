//! Pencarian RAMA: pembangun URL sederhana + parser halaman hasil.
//!
//! Bentuk URL [HASIL-INSPEKSI] `docs/rea/rama/02-search.md`:
//! `/cgi/search/archive/simple?screen=Search&dataset=archive&q=…`
//! dengan 41 tautan karya pada uji `q=uji` dan pola `search_offset: true`
//! (halaman berikutnya tersedia).

use rama_types::SearchPage;
use scraper::Html;
use thiserror::Error;
use url::Url;

#[derive(Debug, Error)]
pub enum Error {
    #[error("URL tidak valid: {0}")]
    Url(#[from] url::ParseError),

    #[error(transparent)]
    Browse(#[from] rama_browse::Error),

    #[error(transparent)]
    Parse(#[from] rama_parse::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

/// URL pencarian sederhana (dataset `archive`).
///
/// `offset` menambahkan `search_offset` — nama parameter diambil dari
/// tautan halaman hasil itu sendiri, bukan tebakan.
pub fn simple_search_url(base: &str, query: &str, offset: Option<u32>) -> Result<String> {
    let mut url = Url::parse(base)?;
    url.set_path("/cgi/search/archive/simple");
    {
        let mut pairs = url.query_pairs_mut();
        pairs.append_pair("screen", "Search");
        pairs.append_pair("dataset", "archive");
        pairs.append_pair("q", query);
        if let Some(n) = offset {
            pairs.append_pair("search_offset", &n.to_string());
        }
    }
    Ok(url.into())
}

/// Parse halaman hasil pencarian: entri karya + offset halaman berikutnya.
pub fn parse_results(doc: &Html, limit: usize) -> Result<SearchPage> {
    let items = rama_browse::parse_eprint_list(doc, limit)?;
    let next_offset = find_next_offset(doc)?;
    Ok(SearchPage { items, next_offset })
}

/// Offset halaman berikutnya dari tautan `search_offset=` mana pun di halaman.
fn find_next_offset(doc: &Html) -> Result<Option<u32>> {
    let pattern = "a[href*=\"search_offset=\"]";
    let link_sel = rama_parse::sel(pattern)?;
    for element in doc.select(&link_sel) {
        let href = element.value().attr("href").unwrap_or_default();
        if let Some(n) = offset_from_href(href) {
            return Ok(Some(n));
        }
    }
    Ok(None)
}

/// Angka setelah `search_offset=` dalam href; `None` bila tidak ada/kosong.
pub fn offset_from_href(href: &str) -> Option<u32> {
    let idx = href.find("search_offset=")?;
    let rest = &href[idx + "search_offset=".len()..];
    let end = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    if end == 0 {
        return None;
    }
    rest[..end].parse().ok()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn url_pencarian_sederhana_bentuk_baku() {
        assert_eq!(
            simple_search_url("https://rama.unimal.ac.id", "teknik informatika", None).unwrap(),
            "https://rama.unimal.ac.id/cgi/search/archive/simple?screen=Search&dataset=archive&q=teknik+informatika"
        );
    }

    #[test]
    fn url_pencarian_dengan_offset() {
        let url =
            simple_search_url("https://rama.unimal.ac.id", "uji", Some(20)).unwrap();
        assert!(url.contains("q=uji"));
        assert!(url.contains("search_offset=20"));
        let url_bersih =
            simple_search_url("https://rama.unimal.ac.id", "uji", None).unwrap();
        assert!(!url_bersih.contains("search_offset"));
    }

    #[test]
    fn offset_from_href_valid_dan_tidak_valid() {
        assert_eq!(
            offset_from_href("/cgi/search/archive/simple?q=uji&search_offset=20"),
            Some(20)
        );
        assert_eq!(offset_from_href("?search_offset=40#bagian"), Some(40));
        assert_eq!(offset_from_href("?q=uji"), None);
        assert_eq!(offset_from_href("?search_offset="), None);
        assert_eq!(offset_from_href("?search_offset=abc"), None);
    }

    #[test]
    fn parse_results_entri_dan_halaman_berikutnya() {
        let html = r#"<!DOCTYPE html>
<html><head><title>Hasil Pencarian</title></head><body>
<ol>
  <li><a href="/id/eprint/101">Karya A</a></li>
  <li><a href="/id/eprint/102">Karya B</a></li>
</ol>
<a href="/cgi/search/archive/simple?q=uji&amp;search_offset=20">Next</a>
</body></html>"#;
        let doc = Html::parse_document(html);
        let page = parse_results(&doc, 10).unwrap();
        assert_eq!(page.items.len(), 2);
        assert_eq!(page.items[0].id, "101");
        assert_eq!(page.next_offset, Some(20));

        let tanpa_next = Html::parse_document(
            "<html><body><a href=\"/id/eprint/1\">Satu</a></body></html>",
        );
        let halaman_akhir = parse_results(&tanpa_next, 10).unwrap();
        assert_eq!(halaman_akhir.items.len(), 1);
        assert_eq!(halaman_akhir.next_offset, None);
    }
}
