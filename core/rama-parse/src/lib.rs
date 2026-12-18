//! Parser HTML ringan untuk inti aplikasi.
//!
//! Fokusnya struktural: judul, tautan, bentuk form, dan absolutisasi URL.
//! Teks isi halaman hanya dipotong (`clip`) untuk keperluan struktural —
//! sanitasi akhir isi ada di lapisan presentasi (lihat docs/ARCHITECTURE.md).

use scraper::{Html, Selector};
use thiserror::Error;
use url::Url;

#[derive(Debug, Error)]
pub enum Error {
    #[error("selector CSS tidak valid: {0}")]
    Selector(String),

    #[error("URL tidak valid: {0}")]
    Url(#[from] url::ParseError),
}

pub type Result<T> = std::result::Result<T, Error>;

/// Kompile selector CSS dengan galat bertipe.
pub fn sel(pattern: &str) -> Result<Selector> {
    Selector::parse(pattern).map_err(|_| Error::Selector(pattern.to_string()))
}

/// Memotong teks pada batas karakter aman (multi-byte), tanpa memotong huruf.
pub fn clip(text: &str, max: usize) -> String {
    if max == 0 {
        return String::new();
    }
    let squashed = squash(text);
    if squashed.chars().count() <= max {
        return squashed;
    }
    let mut out: String = squashed.chars().take(max.saturating_sub(1)).collect();
    out.push('…');
    out
}

/// Merapikan spasi berturut-turut menjadi satu.
pub fn squash(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Judul dokumen (`<title>`), dipotong; `None` bila tidak ada.
pub fn page_title(doc: &Html) -> Option<String> {
    let selector = sel("title").ok()?;
    let text = doc.select(&selector).next()?.text().collect::<String>();
    let title = clip(&text, 120);
    if title.is_empty() {
        None
    } else {
        Some(title)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkInfo {
    pub text: String,
    pub href: String,
}

/// Kumpulkan tautan sesuai selector, dibatasi `limit`.
pub fn links(doc: &Html, selector: &str, limit: usize) -> Result<Vec<LinkInfo>> {
    let selector = sel(selector)?;
    if limit == 0 {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for element in doc.select(&selector) {
        let href = element.value().attr("href").unwrap_or_default().to_string();
        if href.is_empty() {
            continue;
        }
        out.push(LinkInfo {
            text: clip(&element.text().collect::<String>(), 80),
            href,
        });
        if out.len() >= limit {
            break;
        }
    }
    Ok(out)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldInfo {
    pub tag: String,
    pub name: String,
    pub kind: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormInfo {
    pub action: String,
    pub method: String,
    pub fields: Vec<FieldInfo>,
}

/// Struktur semua form: action, method, dan nama field (bukan nilainya).
pub fn forms(doc: &Html) -> Result<Vec<FormInfo>> {
    let form_selector = sel("form")?;
    let field_selector = sel("input, select, textarea")?;
    let mut out = Vec::new();
    for form in doc.select(&form_selector) {
        let action = form.value().attr("action").unwrap_or_default().to_string();
        let method = form.value().attr("method").unwrap_or("get").to_lowercase();
        let mut fields = Vec::new();
        for field in form.select(&field_selector) {
            let name = field.value().attr("name").unwrap_or_default().to_string();
            if name.is_empty() {
                continue;
            }
            let tag = field.value().name().to_string();
            let kind = field.value().attr("type").unwrap_or(&tag).to_string();
            // Nilai field tidak disimpan, termasuk input hidden:
            // nilainya dapat berupa token CSRF atau penanda sesi.
            fields.push(FieldInfo { tag, name, kind });
        }
        out.push(FormInfo {
            action,
            method,
            fields,
        });
    }
    Ok(out)
}

/// Judul bagian h1–h3 (teks struktural), dibatasi `limit`.
pub fn headings(doc: &Html, limit: usize) -> Result<Vec<String>> {
    let selector = sel("h1, h2, h3")?;
    if limit == 0 {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for element in doc.select(&selector) {
        let text = clip(&element.text().collect::<String>(), 120);
        if !text.is_empty() {
            out.push(text);
        }
        if out.len() >= limit {
            break;
        }
    }
    Ok(out)
}

/// Gabungkan `href` relatif ke `base` absolut.
pub fn absolutize(base: &str, href: &str) -> Result<String> {
    let base = Url::parse(base)?;
    Ok(base.join(href)?.to_string())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use proptest::prelude::*;

    const CONTOH: &str = r#"<!DOCTYPE html>
<html>
<head><title>  Judul Uji - RAMA   Unimal </title></head>
<body>
<h2>Bagian Satu</h2>
<a href="/id/eprint/1">Karya Pertama</a>
<a href="https://contoh.test/dua">Karya Dua</a>
<a href="">Tanpa Tautan</a>
<form action="/cgi/search/simple" method="get">
  <input type="hidden" name="dataset" value="eprint">
  <input type="text" name="q" value="">
  <input type="submit" value="Kirim">
</form>
<h3>Bagian Dua</h3>
</body>
</html>"#;

    fn doc(html: &str) -> Html {
        Html::parse_document(html)
    }

    #[test]
    fn page_title_rapikan_dan_potong() {
        let d = doc(CONTOH);
        assert_eq!(page_title(&d).unwrap(), "Judul Uji - RAMA Unimal");
        let panjang = doc("<html><head><title>x</title></head><body></body></html>");
        assert_eq!(page_title(&panjang).unwrap(), "x");
        let kosong = doc("<html><body><p>tanpa judul</p></body></html>");
        assert_eq!(page_title(&kosong), None);
    }

    #[test]
    fn clip_multi_byte_aman() {
        assert_eq!(clip("abc", 10), "abc");
        assert_eq!(clip("abcdef", 4), "abc…");
        assert_eq!(clip("  spasi   rapat  ", 99), "spasi rapat");
        assert_eq!(clip("huruf panjang sekali", 6), "huruf…");
    }

    #[test]
    fn links_batas_dan_skip_href_kosong() {
        let d = doc(CONTOH);
        let semua = links(&d, "a", 10).unwrap();
        assert_eq!(semua.len(), 2);
        assert_eq!(semua[0].href, "/id/eprint/1");
        assert_eq!(semua[0].text, "Karya Pertama");
        let dibatasi = links(&d, "a", 1).unwrap();
        assert_eq!(dibatasi.len(), 1);
    }

    #[test]
    fn forms_nama_field_bukan_nilai() {
        let d = doc(CONTOH);
        let semua = forms(&d).unwrap();
        assert_eq!(semua.len(), 1);
        let form = &semua[0];
        assert_eq!(form.action, "/cgi/search/simple");
        assert_eq!(form.method, "get");
        let names: Vec<&str> = form.fields.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, vec!["dataset", "q"]);
        let hidden = &form.fields[0];
        assert_eq!(hidden.kind, "hidden");
        assert_eq!(form.fields[0].name, "dataset");
        assert_eq!(form.fields[1].name, "q");
    }

    #[test]
    fn headings_terbatas_h1_h3() {
        let d = doc(CONTOH);
        assert_eq!(headings(&d, 10).unwrap(), vec!["Bagian Satu", "Bagian Dua"]);
        assert_eq!(headings(&d, 1).unwrap(), vec!["Bagian Satu"]);
    }

    #[test]
    fn absolutize_relatif_dan_mutlak() {
        let base = "https://rama.unimal.ac.id/view/year/";
        assert_eq!(
            absolutize(base, "/id/eprint/1").unwrap(),
            "https://rama.unimal.ac.id/id/eprint/1"
        );
        assert_eq!(
            absolutize(base, "2026").unwrap(),
            "https://rama.unimal.ac.id/view/year/2026"
        );
        assert_eq!(
            absolutize(base, "https://contoh.test/x").unwrap(),
            "https://contoh.test/x"
        );
        assert!(absolutize("bukan url", "x").is_err());
    }

    #[test]
    fn batas_nol_menghasilkan_teks_dan_daftar_kosong() {
        let d = doc(CONTOH);
        assert_eq!(clip("teks", 0), "");
        assert!(links(&d, "a", 0).unwrap().is_empty());
        assert!(headings(&d, 0).unwrap().is_empty());
    }

    // Sifat pada input sembarang (§13.2): kontrak output terpenuhi tanpa
    // panic — melengkapi uji contoh tetap di atas.
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(256))]

        #[test]
        fn squash_idempoten_dan_rapi(s in ".*") {
            let sekali = squash(&s);
            let ulang = squash(&sekali);
            prop_assert_eq!(ulang.as_str(), sekali.as_str());
            prop_assert!(!sekali.starts_with(' ') && !sekali.ends_with(' '));
            prop_assert!(!sekali.contains("  "));
        }

        #[test]
        fn clip_idempoten_dan_sesuai_batas(s in ".*", max in 0usize..=100) {
            let dipotong = clip(&s, max);
            prop_assert!(dipotong.chars().count() <= max);
            let ulang = clip(&dipotong, max);
            prop_assert_eq!(ulang.as_str(), dipotong.as_str());
        }

        #[test]
        fn absolutize_href_sembarang_hasil_selalu_sah(href in ".*") {
            let base = "https://rama.unimal.ac.id/view/year/";
            if let Ok(hasil) = absolutize(base, &href) {
                prop_assert!(Url::parse(&hasil).is_ok());
            }
        }
    }
}
