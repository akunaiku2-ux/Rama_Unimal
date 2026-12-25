//! Jelajah katalog RAMA: pembangun URL + parser halaman **nyata**.
//!
//! Aturan fase F3: **tanpa panen massal** — krate ini hanya mem-parse halaman
//! yang diminta pengguna; batas halaman dipegang pemanggil
//! (docs/ARCHITECTURE.md).
//!
//! Struktur diverifikasi lewat inspeksi `browse` [HASIL-INSPEKSI] run
//! 49113683268–49124549276 (docs/DECISION_LOG.md D-030):
//! - indeks kategori memakai tautan **relatif** (`2026.html`, `T1.html`,
//!   `EKP/`, `NAMA=3A=3A.html`) yang harus diresolusi terhadap halaman indeks
//!   (`/view/<kategori>/`) — tautan akar dari indeks (mis. `/EKP/`) = 404;
//! - daftar item per tahun: halaman view melebihi batas server (2000) →
//!   pakai **exportview RSS** `/cgi/exportview/year/<T>/RSS2/<T>.xml`;
//! - divisi: `/view/divisions/<slug>/` memuat daftar **tahun** (relatif),
//!   lalu `/view/divisions/<slug>/<T>.html` memuat item;
//! - penulis: indeks penuh (huruf `index.*.html` = 404, dilewati),
//!   halaman `/view/creators/<ter-encode>.html` berisi item;
//! - beranda: fragment `latest_tool?mode=fplatest` + tabel `stats/get`.

use std::collections::HashSet;

use rama_parse::{absolutize, clip, sel, squash};
use rama_types::{BrowseEntry, ItemSummary};
use scraper::{ElementRef, Html};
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

/// URL RSS exportview per tahun — **sumber daftar tahun yang sah**
/// (halaman view melebihi batas2000) [HASIL-INSPEKSI run 49113683268].
pub fn year_rss_url(base: &str, year: &str) -> Result<String> {
    let mut url = Url::parse(base)?;
    url.set_path(&format!("/cgi/exportview/year/{year}/RSS2/{year}.xml"));
    url.set_query(None);
    Ok(url.into())
}

/// URL RSS exportview untuk view lain (mis. subjek) — cadangan bila halaman
/// view melebihi batas [HIPOTESIS pola; diverifikasi lewat probe inspeksi].
pub fn exportview_rss_url(base: &str, view: &str, value: &str) -> Result<String> {
    let mut url = Url::parse(base)?;
    url.set_path(&format!("/cgi/exportview/{view}/{value}/RSS2/{value}.xml"));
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

/// Tahun pertama yang terbaca sebagai empat digit wajar (1900–2100) pada teks.
pub fn tahun_dari_teks(teks: &str) -> Option<i32> {
    let chars: Vec<char> = teks.chars().collect();
    for window in chars.windows(4) {
        let kandidat: String = window.iter().collect();
        if kandidat.chars().all(|c| c.is_ascii_digit()) {
            if let Ok(n) = kandidat.parse::<i32>() {
                if (1900..=2100).contains(&n) {
                    return Some(n);
                }
            }
        }
    }
    None
}

/// Angka pertama pada teks (untuk jumlah unduhan pada tabel statistik).
pub fn angka_dari(teks: &str) -> Option<u32> {
    let mut run = String::new();
    for c in teks.chars() {
        if c.is_ascii_digit() {
            run.push(c);
        } else if !run.is_empty() {
            break;
        }
    }
    if run.is_empty() {
        None
    } else {
        run.parse().ok()
    }
}

/// Entri kategori dari halaman indeks **nyata**: tautan relatif diresolusi
/// terhadap `page_url`, disaring ke path `/view/<kategori>/` (self-nav dan
/// tautan rusak seperti huruf `index.*` dibuang).
pub fn parse_category_list(
    doc: &Html,
    page_url: &str,
    category: Category,
) -> Result<Vec<BrowseEntry>> {
    let prefix = format!("/view/{}/", category.segment());
    let index_path = Url::parse(page_url)?.path().to_string();
    let link_sel = sel("a[href]")?;

    let mut out: Vec<BrowseEntry> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for element in doc.select(&link_sel).take(2000) {
        let href = element.value().attr("href").unwrap_or_default();
        if href.is_empty() {
            continue;
        }
        let Ok(resolved) = absolutize(page_url, href) else {
            continue;
        };
        let Ok(parsed) = Url::parse(&resolved) else {
            continue;
        };
        let path = parsed.path().to_string();
        if !path.starts_with(&prefix) || path == index_path {
            continue;
        }
        let basis = path.rsplit('/').next().unwrap_or_default().to_string();
        let cocok = match category {
            Category::Year => {
                basis.ends_with(".html")
                    && !basis[..basis.len() - 5].is_empty()
                    && basis[..basis.len() - 5].chars().all(|c| c.is_ascii_digit())
            }
            Category::Subjects => basis.ends_with(".html") && basis != "subjects.html",
            Category::Divisions => path.len() > prefix.len(),
            Category::Creators => basis.ends_with(".html") && !basis.starts_with("index."),
        };
        if !cocok || !seen.insert(path.clone()) {
            continue;
        }
        let mut label = clip(&squash(&element.text().collect::<String>()), 80);
        if label.is_empty() {
            label = basis.trim_end_matches(".html").to_string();
        }
        if label.is_empty() {
            continue;
        }
        out.push(BrowseEntry {
            label,
            count: 0,
            href: resolved,
        });
    }
    Ok(out)
}

/// Daftar tahun anak pada halaman divisi (`/view/divisions/<slug>/`):
/// tautan relatif `YYYY.html` → entri bertahun.
pub fn parse_year_children(doc: &Html, page_url: &str) -> Result<Vec<BrowseEntry>> {
    let prefix = Url::parse(page_url)?.path().to_string();
    let link_sel = sel("a[href]")?;

    let mut out: Vec<BrowseEntry> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for element in doc.select(&link_sel).take(400) {
        let href = element.value().attr("href").unwrap_or_default();
        if href.is_empty() {
            continue;
        }
        let Ok(resolved) = absolutize(page_url, href) else {
            continue;
        };
        let Ok(parsed) = Url::parse(&resolved) else {
            continue;
        };
        let path = parsed.path().to_string();
        if !path.starts_with(&prefix) || path == prefix {
            continue;
        }
        let basis = path.rsplit('/').next().unwrap_or_default().to_string();
        if !basis.ends_with(".html") {
            continue;
        }
        let stem = &basis[..basis.len() - 5];
        if stem.is_empty() || !stem.chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        if !seen.insert(path.clone()) {
            continue;
        }
        out.push(BrowseEntry {
            label: stem.to_string(),
            count: 0,
            href: resolved,
        });
    }
    Ok(out)
}

/// Daftar karya dari halaman hasil/halaman daftar: tautan `/id/eprint/<n>`.
///
/// Penulis/tahun diekstrak hanya dari struktur hasil terverifikasi
/// (`tr.ep_search_result`); halaman view lain tetap memakai fallback kosong.
pub fn parse_eprint_list(doc: &Html, limit: usize) -> Result<Vec<ItemSummary>> {
    let pattern = "a[href*=\"/id/eprint/\"]";
    let link_sel = sel(pattern)?;
    let author_sel = sel("span.person_name")?;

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
        let title = clip(&squash(&element.text().collect::<String>()), 300);
        if title.is_empty() {
            continue;
        }
        // Struktur asli server: tautan berada di tr.ep_search_result,
        // penulis memakai span.person_name, sedangkan tahun berupa teks
        // polos "(2026)". Halaman tanpa penanda baris mempertahankan
        // fallback lama dan tidak mengarang metadata dari teks bebas.
        let mut authors = Vec::new();
        let mut year = None;
        if let Some(row) = element.ancestors().filter_map(ElementRef::wrap).find(|e| {
            e.value()
                .attr("class")
                .is_some_and(|c| c.split_whitespace().any(|k| k == "ep_search_result"))
        }) {
            authors = row
                .select(&author_sel)
                .map(|n| clip(&squash(&n.text().collect::<String>()), 120))
                .filter(|name| !name.is_empty())
                .collect();
            year = tahun_dari_teks(&squash(&row.text().collect::<String>()));
        }
        out.push(ItemSummary {
            id,
            title,
            authors,
            year,
            subject: None,
        });
        if out.len() >= limit {
            break;
        }
    }
    Ok(out)
}

/// Ambil isi tag sederhana `<tag>…</tag>` dari satu blok; `""` bila tak ada.
fn tag_teks(blok: &str, tag: &str) -> String {
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let Some(o) = blok.find(&open) else {
        return String::new();
    };
    let sisa = &blok[o + open.len()..];
    let Some(t) = sisa.find('>') else {
        return String::new();
    };
    let isi = &sisa[t + 1..];
    let Some(c) = isi.find(&close) else {
        return String::new();
    };
    tanpa_tag(&isi[..c].replace("<![CDATA[", "").replace("]]>", ""))
}

/// Buang sisa tag HTML dari teks.
fn tanpa_tag(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut dalam_tag = false;
    for c in raw.chars() {
        match c {
            '<' => dalam_tag = true,
            '>' => dalam_tag = false,
            _ if !dalam_tag => out.push(c),
            _ => {}
        }
    }
    squash(&out)
}

/// Parse RSS2 exportview menjadi daftar karya (judul + tautan + tahun).
pub fn parse_rss_list(xml: &str, limit: usize) -> Vec<ItemSummary> {
    let mut out: Vec<ItemSummary> = Vec::new();
    let mut sisa = xml;
    while let Some(i) = sisa.find("<item>") {
        let setelah = &sisa[i + "<item>".len()..];
        let Some(j) = setelah.find("</item>") else {
            break;
        };
        let blok = &setelah[..j];
        sisa = &setelah[j + "</item>".len()..];

        let link = tag_teks(blok, "link");
        let title = tag_teks(blok, "title");
        let Some(id) = eprint_id_from_href(&link) else {
            continue;
        };
        if title.is_empty() {
            continue;
        }
        let penulis = tag_teks(blok, "dc:creator");
        let tahun = tahun_dari_teks(&tag_teks(blok, "pubDate"));
        out.push(ItemSummary {
            id,
            title,
            authors: if penulis.is_empty() {
                Vec::new()
            } else {
                vec![penulis]
            },
            year: tahun,
            subject: None,
        });
        if out.len() >= limit {
            break;
        }
    }
    out
}

/// Parse fragment terbaru beranda (`latest_tool?mode=fplatest`) — 20 karya
/// terbaru: penulis, tahun, judul, tautan [HASIL-INSPEKSI run 49113683268].
pub fn parse_fplatest(html: &str, base: &str) -> Vec<ItemSummary> {
    let doc = Html::parse_document(html);
    let Ok(item_sel) = sel(".ep_latest_tool_result") else {
        return Vec::new();
    };
    let Ok(name_sel) = sel("span.person_name") else {
        return Vec::new();
    };
    let Ok(link_sel) = sel("a[href]") else {
        return Vec::new();
    };
    let mut out: Vec<ItemSummary> = Vec::new();
    for element in doc.select(&item_sel).take(30) {
        let teks = squash(&element.text().collect::<String>());
        let tahun = tahun_dari_teks(&teks);
        let penulis = element
            .select(&name_sel)
            .next()
            .map(|n| clip(&squash(&n.text().collect::<String>()), 120))
            .unwrap_or_default();
        let Some(link) = element.select(&link_sel).next() else {
            continue;
        };
        let href = link.value().attr("href").unwrap_or_default();
        let Ok(absolut) = absolutize(base, href) else {
            continue;
        };
        let Some(id) = eprint_id_from_href(&absolut) else {
            continue;
        };
        let judul = clip(&squash(&link.text().collect::<String>()), 300);
        if judul.is_empty() {
            continue;
        }
        out.push(ItemSummary {
            id,
            title: judul,
            authors: if penulis.is_empty() {
                Vec::new()
            } else {
                vec![penulis]
            },
            year: tahun,
            subject: None,
        });
    }
    out
}

/// Satu baris tabel statistik beranda (unduhan/penulis).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatRow {
    pub label: String,
    /// Tautan karya bila ada (tabel unduhan); penulis tanpa tautan.
    pub href: Option<String>,
    pub count: u32,
}

/// Parse tabel `irstats2_table` dari `cgi/stats/get` (unduhan atau penulis)
/// [HASIL-INSPEKSI run 49117246153/49118396369].
pub fn parse_stats_table(html: &str, base: &str, limit: usize) -> Vec<StatRow> {
    let doc = Html::parse_document(html);
    let Ok(row_sel) = sel("table.irstats2_table tr") else {
        return Vec::new();
    };
    let Ok(obj_sel) = sel("td.irstats2_table_cell_object") else {
        return Vec::new();
    };
    let Ok(cnt_sel) = sel("td.irstats2_table_cell_count") else {
        return Vec::new();
    };
    let Ok(anchor_sel) = sel("a[href]") else {
        return Vec::new();
    };
    let mut out: Vec<StatRow> = Vec::new();
    for row in doc.select(&row_sel).take(limit * 2) {
        let Some(obj) = row.select(&obj_sel).next() else {
            continue;
        };
        let label = clip(&squash(&obj.text().collect::<String>()), 120);
        if label.is_empty() {
            continue;
        }
        let href = obj.select(&anchor_sel).next().and_then(|a| {
            let raw = a.value().attr("href").unwrap_or_default();
            if raw.is_empty() {
                None
            } else {
                absolutize(base, raw).ok()
            }
        });
        let count = row
            .select(&cnt_sel)
            .next()
            .map(|c| angka_dari(&c.text().collect::<String>()))
            .unwrap_or(None)
            .unwrap_or(0);
        out.push(StatRow { label, href, count });
        if out.len() >= limit {
            break;
        }
    }
    out
}

/// Halaman view melebihi batas server (`max_items`2000)?
pub fn batas_terlampaui(body: &str) -> bool {
    body.contains("exceeded system limits")
}

/// Tautan dokumen (mis. PDF) pada halaman item — URL absolut + label +
/// perkiraan ukuran dari teks tautan ("Download (418kB)").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentLink {
    pub url: String,
    pub label: String,
    /// Perkiraan byte dari pola `(n kB|MB|B)` — hanya petunjuk.
    pub bytes: Option<u64>,
}

/// Kumpulkan tautan `.pdf` dari halaman item; absolut terhadap `base`,
/// dedupe URL (tautan kosong-berlabel digabung dengan ber-label).
pub fn parse_document_links(doc: &Html, base: &str, limit: usize) -> Result<Vec<DocumentLink>> {
    // Selector `a[href]` + penyaringan `.pdf` huruf-kecil-di-kode:
    // atribut CSS bersifat case-sedangkan `laporan.PDF` nyata ada.
    let link_sel = sel("a[href]")?;
    let mut out: Vec<DocumentLink> = Vec::new();
    let mut indeks: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    for element in doc.select(&link_sel) {
        let href = element.value().attr("href").unwrap_or_default();
        if href.is_empty() {
            continue;
        }
        let Ok(url) = absolutize(base, href) else {
            continue;
        };
        let bersih = url
            .split(['?', '#'])
            .next()
            .unwrap_or(&url)
            .to_ascii_lowercase();
        if !bersih.ends_with(".pdf") {
            continue;
        }
        let teks = squash(&element.text().collect::<String>());
        let label = clip(&teks, 80);
        let bytes = parse_size_hint(&teks);
        match indeks.get(&url) {
            Some(&idx) => {
                if out[idx].label.is_empty() && !label.is_empty() {
                    out[idx].label = label;
                    if out[idx].bytes.is_none() {
                        out[idx].bytes = bytes;
                    }
                }
            }
            None => {
                indeks.insert(url.clone(), out.len());
                out.push(DocumentLink { url, label, bytes });
                if out.len() >= limit {
                    break;
                }
            }
        }
    }
    Ok(out)
}

/// Perkiraan ukuran byte dari pola `(418kB)` / `(1.5MB)` dalam teks.
pub fn parse_size_hint(text: &str) -> Option<u64> {
    let mulai = text.find('(')?;
    let rest = &text[mulai + 1..];
    let akhir = rest.find(')')?;
    let inner = rest[..akhir].trim();
    let batas = inner.find(|c: char| !c.is_ascii_digit() && c != '.')?;
    let angka: f64 = inner[..batas].parse().ok()?;
    let satuan = inner[batas..].trim().to_ascii_lowercase();
    let faktor: f64 = match satuan.as_str() {
        "b" => 1.0,
        "kb" => 1024.0,
        "mb" => 1024.0 * 1024.0,
        _ => return None,
    };
    Some((angka * faktor) as u64)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use proptest::prelude::*;

    // Bentuk nyata: tautan relatif pada indeks view (bukan `/view/...` penuh).
    const INDEKS_TAHUN: &str = r#"<div>
<ul>
  <li><a href="2026.html">2026</a></li>
  <li><a href="2025.html">2025</a></li>
  <li><a href="../">Up a level</a></li>
</ul>
<a href="/">Home</a>
<a href="/view/year/">By Years</a>
</div>"#;

    const INDEKS_SUBJEK: &str = r#"<div>
<a href="subjects.html">Library of Congress Subject Areas</a>
<a href="T1.html">T Technology &gt; T Technology (General)</a>
<a href="A.html">A General Works</a>
<a href="/id/eprint/1">Panduan</a>
</div>"#;

    const INDEKS_DIVISI: &str = r#"<div>
<a href="../">Up a level</a>
<a href="../divisions/">Universitas Malikussaleh</a>
<a href="FEB/">Fakultas Ekonomi dan Bisnis</a>
<a href="EKP/">60201 - Jurusan Ekonomi Pembangunan</a>
</div>"#;

    const INDEKS_PENULIS: &str = r#"<div>
<a href="index.B.html">B</a>
<a href="index.C.html">C</a>
<a href="AAFIA=3AAAFIA=3A=3A.html">AAFIA, AAFIA</a>
<a href="Abdullah=3AIzza=3A=3A.html">Abdullah, Izza</a>
</div>"#;

    const HALAMAN_HASIL: &str = r#"<div>
<ol>
  <li><a href="/id/eprint/110">Judul Karya Satu</a></li>
  <li><a href="/id/eprint/111?q=1">Judul Karya Dua</a></li>
  <li><a href="/id/eprint/110">Judul Karya Satu (duplikat)</a></li>
  <li><a href="/id/eprint/abc">Tautan bukan angka</a></li>
  <li><a href="/id/eprint/112"></a></li>
  <li><a href="https://contoh.test/id/eprint/113">Karya Luar</a></li>
</ol>
</div>"#;

    fn parse(html: &str) -> Html {
        Html::parse_document(html)
    }

    #[test]
    fn url_kategori_dan_rss_tahun() {
        assert_eq!(
            category_index_url("https://rama.unimal.ac.id", Category::Year).unwrap(),
            "https://rama.unimal.ac.id/view/year/"
        );
        assert_eq!(
            year_rss_url("https://rama.unimal.ac.id", "2026").unwrap(),
            "https://rama.unimal.ac.id/cgi/exportview/year/2026/RSS2/2026.xml"
        );
        assert_eq!(
            exportview_rss_url("https://rama.unimal.ac.id", "subjects", "T1").unwrap(),
            "https://rama.unimal.ac.id/cgi/exportview/subjects/T1/RSS2/T1.xml"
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
    fn helper_tahun_dan_angka() {
        assert_eq!(tahun_dari_teks("(2026)"), Some(2026));
        assert_eq!(
            tahun_dari_teks("Fri, 11 Dec 2026 09:46:16 +0700"),
            Some(2026)
        );
        assert_eq!(tahun_dari_teks("tanpa tahun"), None);
        assert_eq!(angka_dari("525"), Some(525));
        assert_eq!(angka_dari(" 42 "), Some(42));
        assert_eq!(angka_dari("kosong"), None);
        assert_eq!(extract_count("2026 (3264)"), 3264);
        assert_eq!(extract_count("tanpa jumlah"), 0);
    }

    #[test]
    fn parse_kategori_relatif_nyata() {
        let base = "https://rama.unimal.ac.id/view/year/";
        let entries = parse_category_list(&parse(INDEKS_TAHUN), base, Category::Year).unwrap();
        let hrefs: Vec<&str> = entries.iter().map(|e| e.href.as_str()).collect();
        assert_eq!(
            hrefs,
            vec![
                "https://rama.unimal.ac.id/view/year/2026.html",
                "https://rama.unimal.ac.id/view/year/2025.html",
            ],
            "self-nav & tautan akar dibuang: {hrefs:?}"
        );
        assert_eq!(entries[0].label, "2026");

        let base_subjek = "https://rama.unimal.ac.id/view/subjects/";
        let subjek =
            parse_category_list(&parse(INDEKS_SUBJEK), base_subjek, Category::Subjects).unwrap();
        let shrefs: Vec<&str> = subjek.iter().map(|e| e.href.as_str()).collect();
        assert_eq!(
            shrefs,
            vec![
                "https://rama.unimal.ac.id/view/subjects/T1.html",
                "https://rama.unimal.ac.id/view/subjects/A.html",
            ],
            "subjects.html (induk LCS) & eprint dibuang: {shrefs:?}"
        );
        assert!(subjek[0].label.contains("T Technology"));

        let base_div = "https://rama.unimal.ac.id/view/divisions/";
        let divisi =
            parse_category_list(&parse(INDEKS_DIVISI), base_div, Category::Divisions).unwrap();
        let drefs: Vec<&str> = divisi.iter().map(|e| e.href.as_str()).collect();
        assert_eq!(
            drefs,
            vec![
                "https://rama.unimal.ac.id/view/divisions/FEB/",
                "https://rama.unimal.ac.id/view/divisions/EKP/",
            ],
            "up-a-level & induk universitas dibuang: {drefs:?}"
        );

        let base_pen = "https://rama.unimal.ac.id/view/creators/";
        let penulis =
            parse_category_list(&parse(INDEKS_PENULIS), base_pen, Category::Creators).unwrap();
        let prefs: Vec<&str> = penulis.iter().map(|e| e.href.as_str()).collect();
        assert_eq!(
            prefs,
            vec![
                "https://rama.unimal.ac.id/view/creators/AAFIA=3AAAFIA=3A=3A.html",
                "https://rama.unimal.ac.id/view/creators/Abdullah=3AIzza=3A=3A.html",
            ],
            "huruf index.* dibuang: {prefs:?}"
        );
        assert_eq!(penulis[0].label, "AAFIA, AAFIA");
    }

    #[test]
    fn parse_anak_tahun_divisi() {
        let page = "https://rama.unimal.ac.id/view/divisions/EKP/";
        let html = r#"<div>
<a href="../">Up</a>
<a href="2027.html">2027</a>
<a href="2026.html">2026</a>
<a href="../FEB/">Fakultas</a>
</div>"#;
        let children = parse_year_children(&parse(html), page).unwrap();
        let hrefs: Vec<&str> = children.iter().map(|e| e.href.as_str()).collect();
        assert_eq!(
            hrefs,
            vec![
                "https://rama.unimal.ac.id/view/divisions/EKP/2027.html",
                "https://rama.unimal.ac.id/view/divisions/EKP/2026.html",
            ]
        );
        assert_eq!(children[0].label, "2027");
    }

    #[test]
    fn parse_eprint_dedup_limit_dan_skip() {
        let doc = parse(HALAMAN_HASIL);
        let items = parse_eprint_list(&doc, 10).unwrap();
        let ids: Vec<&str> = items.iter().map(|i| i.id.as_str()).collect();
        // 110 (duplikat dibuang), 111, 113; "abc" dan judul-kosong dilewati
        assert_eq!(ids, vec!["110", "111", "113"]);
        assert_eq!(items[0].title, "Judul Karya Satu");

        let dibatasi = parse_eprint_list(&doc, 1).unwrap();
        assert_eq!(dibatasi.len(), 1);

        let kosong = parse("<div><p>tidak ada</p></div>");
        assert!(parse_eprint_list(&kosong, 5).unwrap().is_empty());
        assert!(items[0].authors.is_empty());
        assert_eq!(items[0].year, None);
    }

    #[test]
    fn parse_eprint_baris_nyata_memuat_penulis_dan_tahun() {
        let html = r#"<table><tr class="ep_search_result">
<td>1.</td><td><span class="person_name">Taqwa, Heru</span> (2026)
<a href="https://rama.unimal.ac.id/id/eprint/18020/"><em>ANALISIS KENDARAAN LISTRIK.</em></a>
S1 thesis, Universitas Malikussaleh.</td></tr>
<tr class="ep_search_result"><td>2.</td><td>
<a href="/id/eprint/18021/">Karya Tanpa Metadata</a></td></tr></table>"#;
        let items = parse_eprint_list(&parse(html), 10).unwrap();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].id, "18020");
        assert_eq!(items[0].title, "ANALISIS KENDARAAN LISTRIK.");
        assert_eq!(items[0].authors, vec!["Taqwa, Heru"]);
        assert_eq!(items[0].year, Some(2026));
        assert!(items[1].authors.is_empty());
        assert_eq!(items[1].year, None);
    }

    #[test]
    fn parse_rss_exportview_nyata() {
        let xml = r#"<?xml version="1.0" encoding="utf-8" ?>
<rss version="2.0"><channel>
<title>RAMA: No conditions.</title>
<item>
  <title>Gambaran Locus Of Control pada Mahasiswa.</title>
  <link>https://rama.unimal.ac.id/id/eprint/24682/</link>
  <pubDate>Fri, 11 Dec 2026 09:46:16 +0700</pubDate>
  <dc:creator><![CDATA[Marpaung, Muhammad Aulia Zikri]]></dc:creator>
</item>
<item>
  <title>EVALUASI TINGKAT KERUSAKAN FASILITAS.</title>
  <link>https://rama.unimal.ac.id/id/eprint/24680</link>
  <pubDate>Fri, 11 Dec 2026 09:42:28 +0700</pubDate>
  <dc:creator></dc:creator>
</item>
</channel></rss>"#;
        let items = parse_rss_list(xml, 10);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].id, "24682");
        assert_eq!(items[0].year, Some(2026));
        assert_eq!(items[0].authors, vec!["Marpaung, Muhammad Aulia Zikri"]);
        assert!(items[1].authors.is_empty());
        assert_eq!(items[1].id, "24680");
        assert!(parse_rss_list("<rss></rss>", 5).is_empty());
    }

    #[test]
    fn parse_fplatest_nyata() {
        let html = r#"<div class="ep_latest_tool_list"><div class="ep_latest_tool_result">
<span class="person_name">Marpaung, Muhammad Aulia Zikri</span> (2026)
<a href="https://rama.unimal.ac.id/id/eprint/24682/"><em>Gambaran Locus Of Control pada Mahasiswa.</em></a>
S1 thesis, Universitas Malikussaleh.
</div><div class="ep_latest_tool_result">
<span class="person_name">Fulan, B</span> (2025)
<a href="/id/eprint/100/"><em>Judul Kedua.</em></a>
</div></div>"#;
        let items = parse_fplatest(html, "https://rama.unimal.ac.id/");
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].id, "24682");
        assert_eq!(items[0].year, Some(2026));
        assert_eq!(items[0].authors, vec!["Marpaung, Muhammad Aulia Zikri"]);
        assert!(items[0].title.contains("Locus Of Control"));
        assert_eq!(items[1].id, "100");
        assert_eq!(items[1].year, Some(2025));
    }

    #[test]
    fn parse_stats_tabel_nyata() {
        let html = r#"<table border="0" class="irstats2_table">
<tr class="irstats2_table_row_even">
  <td class="irstats2_table_cell_order">1.</td>
  <td class="irstats2_table_cell_object"> <a href="https://rama.unimal.ac.id/id/eprint/1/">Panduan RAMA Unimal</a> </td>
  <td class="irstats2_table_cell_count"><div class="irstats2_progress" style="width: 100px"><span>525</span></div></td>
</tr>
<tr class="irstats2_table_row_odd">
  <td class="irstats2_table_cell_order">2.</td>
  <td class="irstats2_table_cell_object"> Gartio, Rahmad Pradana Ritonga</td>
  <td class="irstats2_table_cell_count"><div><span>42</span></div></td>
</tr>
</table>"#;
        let rows = parse_stats_table(html, "https://rama.unimal.ac.id/", 10);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].label, "Panduan RAMA Unimal");
        assert_eq!(
            rows[0].href.as_deref(),
            Some("https://rama.unimal.ac.id/id/eprint/1/")
        );
        assert_eq!(rows[0].count, 525);
        assert_eq!(rows[1].label, "Gartio, Rahmad Pradana Ritonga");
        assert_eq!(rows[1].href, None);
        assert_eq!(rows[1].count, 42);
    }

    #[test]
    fn batas_view_terdeteksi() {
        assert!(batas_terlampaui(
            "The number of items (2001) for this view has exceeded system limits (2000)."
        ));
        assert!(!batas_terlampaui("<div>daftar biasa</div>"));
    }

    #[test]
    fn parse_size_hint_pola_laporan_item() {
        assert_eq!(parse_size_hint("Download (418kB)"), Some(418 * 1024));
        assert_eq!(parse_size_hint("Download (1MB)"), Some(1024 * 1024));
        assert_eq!(parse_size_hint("(512B)"), Some(512));
        assert_eq!(parse_size_hint("(1.5MB)"), Some(1024 * 1024 + 512 * 1024));
        assert_eq!(parse_size_hint("tanpa ukuran"), None);
        assert_eq!(parse_size_hint("(12GB)"), None);
        assert_eq!(parse_size_hint("()"), None);
    }

    #[test]
    fn parse_dokumen_absolut_dedupe_dan_label() {
        let html = r#"<div>
<a href="/id/eprint/1/1/01-Panduan.pdf"></a>
<a href="/id/eprint/1/1/01-Panduan.pdf">Download (418kB)</a>
<a href="/id/eprint/1/2/02-Panduan.pdf">Download (1MB)</a>
<a href="/id/eprint/1/3/catatan.txt">Bukan PDF</a>
<a href="https://contoh.test/laporan.pdf">Eksternal</a>
<a href="/id/eprint/1/4/laporan.PDF?x=1">Bertanya</a>
</div>"#;
        let doc = parse(html);
        let base = "https://rama.unimal.ac.id/id/eprint/1/";
        let docs = parse_document_links(&doc, base, 10).unwrap();
        let urls: Vec<&str> = docs.iter().map(|d| d.url.as_str()).collect();
        assert_eq!(
            urls,
            vec![
                "https://rama.unimal.ac.id/id/eprint/1/1/01-Panduan.pdf",
                "https://rama.unimal.ac.id/id/eprint/1/2/02-Panduan.pdf",
                "https://contoh.test/laporan.pdf",
                "https://rama.unimal.ac.id/id/eprint/1/4/laporan.PDF?x=1",
            ]
        );
        assert_eq!(docs[0].label, "Download (418kB)");
        assert_eq!(docs[0].bytes, Some(418 * 1024));
        assert_eq!(docs[1].bytes, Some(1024 * 1024));

        let dibatasi = parse_document_links(&doc, base, 2).unwrap();
        assert_eq!(dibatasi.len(), 2);
    }

    // Sifat pada input sembarang (§13.2): helper numerik/id tidak panik
    // dan round-trip angka polos dikenali utuh.
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(256))]

        #[test]
        fn extract_count_baca_satu_grup_angka(n in 0u32..=1_000_000) {
            prop_assert_eq!(extract_count(&format!("({n})")), n);
        }

        #[test]
        fn eprint_id_dari_href_bulat(n in 1u32..=1_000_000) {
            let href = format!("https://rama.unimal.ac.id/id/eprint/{n}/");
            prop_assert_eq!(eprint_id_from_href(&href), Some(n.to_string()));
        }
    }
}
