//! Sitasi dari metadata karya — **dihasilkan klien**.
//!
//! Endpoint ekspor server (`/cgi/export/…` JSON/BibTeX/EP3/EndNote) balas 404
//! [HASIL-INSPEKSI `docs/rea/rama/05-exports.md`], sehingga sitasi disusun
//! lokal dari metadata karya (keputusan D-019). Fungsi ini murni dan tanpa
//! jaringan.

use rama_types::ItemSummary;

/// Gabungkan spasi berturut-turut.
fn squash(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Buang kurung kurawal yang bisa merusak struktur BibTeX.
fn bibtex_escape(text: &str) -> String {
    text.replace('{', "").replace('}', "")
}

/// Kunci BibTeX: hanya karakter ASCII alfanumerik.
fn bibtex_key(id: &str) -> String {
    id.chars().filter(|c| c.is_ascii_alphanumeric()).collect()
}

/// Sitasi gaya teks sederhana, mis.
/// `Budi; Siti (2026). Judul Karya. RAMA Unimal — eprint 110.`
pub fn plain(item: &ItemSummary) -> String {
    let penulis = if item.authors.is_empty() {
        "Anon.".to_string()
    } else {
        item.authors.join("; ")
    };
    let tahun = match item.year {
        Some(y) => y.to_string(),
        None => "n.d.".to_string(),
    };
    format!(
        "{penulis} ({tahun}). {}. RAMA Unimal — eprint {}.",
        squash(&item.title),
        item.id
    )
}

/// Sitasi BibTeX `@misc` — tanpa kurung kurawal pada nilai.
pub fn bibtex(item: &ItemSummary) -> String {
    let key = format!("eprint{}", bibtex_key(&item.id));
    let mut out = format!(
        "@misc{{{key},\n  title = {{{}}},",
        bibtex_escape(&squash(&item.title))
    );
    if !item.authors.is_empty() {
        let penulis: Vec<String> = item
            .authors
            .iter()
            .map(|a| bibtex_escape(&squash(a)))
            .collect();
        out.push_str(&format!("\n  author = {{{}}},", penulis.join(" and ")));
    }
    if let Some(tahun) = item.year {
        out.push_str(&format!("\n  year = {{{tahun}}},"));
    }
    out.push_str(&format!(
        "\n  howpublished = {{RAMA Unimal eprint {}}},",
        bibtex_key(&item.id)
    ));
    out.push_str("\n}");
    out
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    fn karya() -> ItemSummary {
        ItemSummary {
            id: "110".to_string(),
            title: "Judul  Karya\nSatu".to_string(),
            authors: vec!["Budi Santoso".to_string(), "Siti Aminah".to_string()],
            year: Some(2026),
            subject: None,
        }
    }

    #[test]
    fn plain_format_lengkap() {
        assert_eq!(
            plain(&karya()),
            "Budi Santoso; Siti Aminah (2026). Judul Karya Satu. RAMA Unimal — eprint 110."
        );
    }

    #[test]
    fn plain_tanpa_penulis_dan_tahun() {
        let mut item = karya();
        item.authors.clear();
        item.year = None;
        assert_eq!(
            plain(&item),
            "Anon. (n.d.). Judul Karya Satu. RAMA Unimal — eprint 110."
        );
    }

    #[test]
    fn bibtex_struktur_dan_escape() {
        let mut item = karya();
        item.title = "Judul {Kurawal} \"Aneh\"".to_string();
        item.id = "110".to_string();
        let out = bibtex(&item);
        assert!(out.starts_with("@misc{eprint110,"));
        assert!(out.contains("title = {Judul Kurawal \"Aneh\"},"));
        assert!(out.contains("author = {Budi Santoso and Siti Aminah},"));
        assert!(out.contains("year = {2026},"));
        assert!(out.contains("howpublished = {RAMA Unimal eprint 110},"));
        assert!(out.ends_with('}'));
        assert!(!out.contains("{{"));
    }

    #[test]
    fn bibtex_tanpa_penulis_tahun() {
        let mut item = karya();
        item.authors.clear();
        item.year = None;
        let out = bibtex(&item);
        assert!(!out.contains("author ="));
        assert!(!out.contains("year ="));
        assert!(out.contains("howpublished = {RAMA Unimal eprint 110},"));
    }
}
