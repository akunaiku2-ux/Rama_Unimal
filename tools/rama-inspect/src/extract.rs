//! Ekstraksi struktural dari HTML/JSON — hanya metadata struktur
//! (tautan, bentuk form, judul bagian), bukan isi teks halaman.

use regex::Regex;
use scraper::{Html, Selector};
use serde_json::Value;

use crate::error::{Error, Result};

pub fn sel(pattern: &str) -> Result<Selector> {
    Selector::parse(pattern).map_err(|_| Error::Selector(pattern.to_string()))
}

/// Kompile regex dengan galat bertipe.
pub fn re(pattern: &str) -> Result<Regex> {
    Ok(Regex::new(pattern)?)
}

/// Memotong teks pada batas karakter aman (multi-byte).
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

pub fn squash(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[derive(Clone)]
pub struct LinkInfo {
    pub text: String,
    pub href: String,
}

impl std::fmt::Debug for LinkInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LinkInfo")
            .field("text_present", &!self.text.is_empty())
            .field("href_present", &!self.href.is_empty())
            .finish_non_exhaustive()
    }
}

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

#[derive(Clone)]
pub struct FieldInfo {
    pub tag: String,
    pub name: String,
    pub kind: String,
    /// Nilai input hidden hanya untuk replay form; tidak boleh ditulis ke laporan.
    pub value: Option<String>,
}

impl std::fmt::Debug for FieldInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FieldInfo")
            .field("tag", &self.tag)
            .field("name", &self.name)
            .field("kind", &self.kind)
            .field("value_present", &self.value.is_some())
            .finish_non_exhaustive()
    }
}

#[derive(Clone)]
pub struct FormInfo {
    pub action: String,
    pub method: String,
    pub fields: Vec<FieldInfo>,
}

impl std::fmt::Debug for FormInfo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FormInfo")
            .field("action_present", &!self.action.is_empty())
            .field("method", &self.method)
            .field("fields", &self.fields)
            .finish_non_exhaustive()
    }
}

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
            // Nilai hidden dipertahankan hanya agar permintaan GET dapat
            // mereproduksi parameter form; renderer laporan tidak boleh mencetaknya.
            let value = if tag == "input" && kind == "hidden" {
                field.value().attr("value").map(str::to_string)
            } else {
                None
            };
            fields.push(FieldInfo {
                tag,
                name,
                kind,
                value,
            });
        }
        out.push(FormInfo {
            action,
            method,
            fields,
        });
    }
    Ok(out)
}

/// Judul bagian h1–h3 (dipakai untuk peta halaman; teks struktural).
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

/// URL internal yang muncul di dalam skrip/blok data — kandidat endpoint AJAX.
pub fn cgi_urls_in_page(body: &str, limit: usize) -> Vec<String> {
    if limit == 0 {
        return Vec::new();
    }
    let Ok(re) = Regex::new(r#"["'](/cgi/[^"'<> \t]+)"#) else {
        return Vec::new();
    };
    let mut out: Vec<String> = Vec::new();
    for cap in re.captures_iter(body) {
        let Some(url) = cap.get(1) else { continue };
        let url = url.as_str();
        if url.contains("${") || url.contains("javascript:") {
            continue;
        }
        if !out.iter().any(|existing| existing == url) {
            out.push(url.to_string());
        }
        if out.len() >= limit {
            break;
        }
    }
    out
}

/// Menjadikan href absolut terhadap basis.
pub fn absolutize(base: &str, href: &str) -> String {
    if href.starts_with("http://") || href.starts_with("https://") {
        return href.to_string();
    }
    if href.starts_with('/') {
        return format!("{base}{href}");
    }
    format!("{base}/{href}")
}

/// Jumlah tautan katalog (dipakai untuk menghitung entri per halaman view).
pub fn count_item_links(doc: &Html) -> usize {
    match sel("a[href*='/id/eprint/']") {
        Ok(selector) => doc.select(&selector).count(),
        Err(_) => 0,
    }
}

/// Konteks pendek di sekitar kemunculan pertama suatu pola (bukti kutipan).
pub fn context_around(body: &str, needle: &str, radius: usize) -> Option<String> {
    let index = body.find(needle)?;
    let mut start = index.saturating_sub(radius);
    while start > 0 && !body.is_char_boundary(start) {
        start -= 1;
    }
    let mut end = (index + needle.len() + radius).min(body.len());
    while end < body.len() && !body.is_char_boundary(end) {
        end += 1;
    }
    Some(clip(&squash(&body[start..end]), radius * 2))
}

/// Bentuk JSON: daftar kunci bertingkat (tanpa nilai data).
pub fn json_shape(value: &Value, depth: usize, max_keys: usize) -> String {
    let mut out = String::new();
    shape_into(value, depth, max_keys, 0, &mut out);
    out
}

fn shape_into(value: &Value, depth: usize, max_keys: usize, level: usize, out: &mut String) {
    let pad = "  ".repeat(level);
    match value {
        Value::Object(map) => {
            if depth == 0 {
                out.push_str(&format!("{pad}{{…}}\n"));
                return;
            }
            for (key, child) in map.iter().take(max_keys) {
                out.push_str(&format!("{pad}- {key}: "));
                match child {
                    Value::Object(_) | Value::Array(_) => {
                        out.push('\n');
                        shape_into(child, depth - 1, max_keys, level + 1, out);
                    }
                    Value::String(_) => out.push_str("teks\n"),
                    Value::Number(_) => out.push_str("angka\n"),
                    Value::Bool(flag) => out.push_str(&format!("{flag}\n")),
                    Value::Null => out.push_str("null\n"),
                }
            }
            if map.len() > max_keys {
                out.push_str(&format!(
                    "{pad}- … (+{} kunci lain)\n",
                    map.len() - max_keys
                ));
            }
        }
        Value::Array(items) => {
            out.push_str(&format!("{pad}[{} elemen]\n", items.len()));
            if let Some(first) = items.first() {
                shape_into(first, depth.saturating_sub(1), max_keys, level + 1, out);
            }
        }
        _ => out.push_str(&format!("{pad}nilai sederhana\n")),
    }
}

/// Mengambil isi atribut `content` dari `<meta name="X">`.
pub fn meta_contents(doc: &Html, name: &str, limit: usize) -> Vec<String> {
    let pattern = format!("meta[name='{}']", name.replace('\'', ""));
    let Ok(selector) = sel(&pattern) else {
        return Vec::new();
    };
    doc.select(&selector)
        .filter_map(|el| el.value().attr("content").map(str::to_string))
        .map(|value| clip(&value, 200))
        .take(limit)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_form_dan_tautan_tidak_mencetak_query_atau_nilai_hidden() {
        let html = r#"<form action="/cgi/login?token=RAHASIA" method="get">
            <input type="hidden" name="authenticity_token" value="RAHASIA">
        </form>
        <a href="/download?token=RAHASIA">teks-rahasia</a>"#;
        let doc = Html::parse_document(html);
        let parsed_forms = forms(&doc)
            .unwrap_or_else(|error| panic!("form parsing failed: {error}"));
        let parsed_links = links(&doc, "a[href]", 5)
            .unwrap_or_else(|error| panic!("link parsing failed: {error}"));

        // Nilai tetap tersedia bagi replay GET, tetapi Debug hanya struktur.
        assert_eq!(parsed_forms[0].fields[0].value.as_deref(), Some("RAHASIA"));
        assert!(parsed_forms[0].action.contains("token=RAHASIA"));
        assert!(parsed_links[0].href.contains("token=RAHASIA"));

        let debug = format!("{parsed_forms:?} {parsed_links:?}");
        assert!(!debug.contains("RAHASIA"));
        assert!(!debug.contains("token="));
        assert!(!debug.contains("teks-rahasia"));
        assert!(debug.contains("authenticity_token"));
        assert!(debug.contains("value_present"));
    }

    #[test]
    fn absolutize_menangani_jenis_href() {
        assert_eq!(absolutize("https://x.test", "/a/b"), "https://x.test/a/b");
        assert_eq!(
            absolutize("https://x.test", "https://y.test/z"),
            "https://y.test/z"
        );
        assert_eq!(absolutize("https://x.test", "c"), "https://x.test/c");
    }

    #[test]
    fn cgi_urls_terdeteksi_dan_terdedup() {
        let html =
            r#"var a = "/cgi/ajax/top"; var b = '/cgi/ajax/top'; var c = "/cgi/ajax/authors?x=1";"#;
        let urls = cgi_urls_in_page(html, 10);
        assert_eq!(urls.len(), 2);
        assert_eq!(urls[0], "/cgi/ajax/top");
    }

    #[test]
    fn clip_aman_multi_byte() {
        assert_eq!(clip("abc", 10), "abc");
        assert_eq!(clip("abcdef", 4), "abc…");
        assert_eq!(clip("áéí", 10), "áéí");
    }

    #[test]
    fn batas_nol_menghasilkan_keluaran_kosong() {
        let doc =
            Html::parse_document("<html><body><h1>Judul</h1><a href='/x'>Tautan</a></body></html>");
        assert_eq!(clip("teks", 0), "");
        assert!(links(&doc, "a", 0).is_ok_and(|items| items.is_empty()));
        assert!(headings(&doc, 0).is_ok_and(|items| items.is_empty()));
        assert!(cgi_urls_in_page(r#""/cgi/search/simple""#, 0).is_empty());
    }

    #[test]
    fn json_shape_menyebut_kunci_tanpa_nilai() {
        let value: Value =
            serde_json::from_str(r#"{"judul":"RAHASIA","jumlah":3}"#).unwrap_or(Value::Null);
        let shape = json_shape(&value, 2, 10);
        assert!(shape.contains("- jumlah: angka"));
        assert!(!shape.contains("RAHASIA"));
    }
}
