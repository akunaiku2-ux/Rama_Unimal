//! Mode `browse` — memetakan struktur HTML yang dibutuhkan untuk scraper
//! data nyata: beranda (terbaru/terpopuler/penulis), jelajah per kategori
//! (tahun/subjek/divisi/penulis), pencarian, halaman item, dan unduhan
//! berkas contoh. Hanya GET dengan jarak ≥1,1 detik; setiap laporan
//! melewati sanitisasi sebelum ditulis (gerbang PII terpisah di CI).

use rama_sanitize::safe_url;
use regex::Regex;
use scraper::Html;

use crate::client::{InspectClient, MethodPolicy};
use crate::error::Result;
use crate::extract::{absolutize, clip, context_around, links, sel, squash};
use crate::{report_header, ua, write_report, Ctx, RunSummary};

pub fn run(ctx: &Ctx) -> Result<RunSummary> {
    let mut client = InspectClient::new(MethodPolicy::ReadOnly, &ua(ctx), ctx.budget)?;
    let mut summary = RunSummary::default();

    inspect_views(ctx, &mut client, &mut summary)?;
    inspect_home(ctx, &mut client, &mut summary)?;
    inspect_search(ctx, &mut client, &mut summary)?;
    inspect_item(ctx, &mut client, &mut summary)?;
    inspect_download(ctx, &mut client, &mut summary)?;
    inspect_ajax(ctx, &mut client, &mut summary)?;

    summary.requests = client.used();
    Ok(summary)
}

/// Regex pola tetap; gagal membangun = pola salah ketik (mustahil terjadi
/// dengan literal di bawah, tetapi lint melarang unwrap/expect).
fn rx(pattern: &str) -> Option<Regex> {
    Regex::new(pattern).ok()
}

fn page_title(doc: &Html) -> String {
    match sel("title") {
        Ok(selector) => doc
            .select(&selector)
            .next()
            .map(|el| clip(&squash(&el.text().collect::<String>()), 120))
            .unwrap_or_default(),
        Err(_) => String::new(),
    }
}

fn parse(body: &str) -> Html {
    Html::parse_document(body)
}

/// Baris ringkas tautan item: `- teks → `href`` (relatif dibuat absolut).
fn item_rows(base: &str, doc: &Html, limit: usize) -> Vec<String> {
    match links(doc, "a[href*='/id/eprint/']", limit) {
        Ok(found) => found
            .into_iter()
            .map(|l| {
                format!(
                    "- {} → `{}`",
                    clip(&squash(&l.text), 90),
                    safe_url(&absolutize(base, &l.href))
                )
            })
            .collect(),
        Err(_) => Vec::new(),
    }
}

/// Baris `<option value>` (daftar tahun/kategori pada halaman view).
fn option_rows(doc: &Html) -> Vec<String> {
    let Ok(selector) = sel("option") else {
        return Vec::new();
    };
    doc.select(&selector)
        .take(80)
        .filter_map(|el| {
            let value = el.value().attr("value").unwrap_or_default();
            let text = squash(&el.text().collect::<String>());
            if value.is_empty() && text.is_empty() {
                None
            } else {
                Some(format!("- `{}` | {}", clip(value, 90), clip(&text, 90)))
            }
        })
        .collect()
}

/// Baris tautan internal view tertentu (mis. `view/subjects/...`).
fn view_rows(base: &str, doc: &Html, pattern: &str, limit: usize) -> Vec<String> {
    let selector = format!("a[href*='{pattern}']");
    match links(doc, &selector, limit) {
        Ok(found) => found
            .into_iter()
            .map(|l| {
                format!(
                    "- {} → `{}`",
                    clip(&squash(&l.text), 90),
                    safe_url(&absolutize(base, &l.href))
                )
            })
            .collect(),
        Err(_) => Vec::new(),
    }
}

/// Tautan view pertama yang menunjuk sub-halaman (bukan indeksnya).
fn first_sub_link(base: &str, doc: &Html, pattern: &str) -> Option<String> {
    let selector = format!("a[href*='{pattern}']");
    let found = links(doc, &selector, 200).ok()?;
    found
        .into_iter()
        .map(|l| safe_url(&absolutize(base, &l.href)))
        .find(|href| {
            // Sub-halaman = segmen tambahan setelah pola view (indeksnya
            // berakhir tepat di pola, mis. /view/subjects/ → tail kosong).
            let tail = href.split(pattern).nth(1).unwrap_or_default();
            !tail.is_empty() && !tail.starts_with('#')
        })
}

/// Ekstrak baris `<item>` pada RSS2 (judul/tanggal/penulis/tautan).
fn rss_rows(xml: &str, limit: usize) -> Vec<String> {
    let Some(item_re) = rx(r"(?s)<item>(.*?)</item>") else {
        return Vec::new();
    };
    let mut rows = Vec::new();
    for caps in item_re.captures_iter(xml).take(limit) {
        let block = &caps[1];
        let field = |tag: &str| -> String {
            let Some(field_re) = rx(&format!(r"(?s)<{tag}[^>]*>(.*?)</{tag}>")) else {
                return String::new();
            };
            field_re
                .captures(block)
                .map(|c| clean_xml_text(&c[1]))
                .unwrap_or_default()
        };
        rows.push(format!(
            "- {} | {} | {} → `{}`",
            clip(&field("title"), 100),
            clip(&field("pubDate"), 40),
            clip(&field("dc:creator"), 60),
            clip(&field("link"), 140)
        ));
    }
    rows
}

fn clean_xml_text(raw: &str) -> String {
    let no_cdata = rx(r"(?s)<!\[CDATA\[(.*?)\]\]>")
        .map(|re| re.replace_all(raw, "$1").into_owned())
        .unwrap_or_else(|| raw.to_string());
    let no_tags = rx(r"<[^>]+>")
        .map(|re| re.replace_all(&no_cdata, " ").into_owned())
        .unwrap_or(no_cdata);
    squash(&no_tags)
}

fn section(title: &str) -> String {
    format!("\n## {title}\n\n")
}

fn inspect_views(ctx: &Ctx, client: &mut InspectClient, summary: &mut RunSummary) -> Result<()> {
    let mut body = report_header(ctx, "10 — Struktur view jelajah");
    let views = [
        ("tahun", "/view/year/"),
        ("subjek", "/view/subjects/"),
        ("divisi", "/view/divisions/"),
        ("penulis", "/view/creators/"),
    ];
    let mut indices: Vec<(&str, &str, String)> = Vec::new();
    for (nama, path) in views {
        let url = format!("{}{}", ctx.base, path);
        body.push_str(&section(&format!("Indeks `{nama}` — `{path}`")));
        match client.get(&url) {
            Ok(fetched) => {
                let doc = parse(&fetched.body);
                body.push_str(&format!(
                    "- Status: {} · URL akhir: `{}`\n- Judul: {}\n- Opsi `<select>` (maks 80):\n",
                    fetched.status,
                    safe_url(&fetched.url),
                    page_title(&doc)
                ));
                for row in option_rows(&doc) {
                    body.push_str(&row);
                    body.push('\n');
                }
                let rows = view_rows(&ctx.base, &doc, path.trim_matches('/'), 15);
                body.push_str(&format!(
                    "\n- Tautan view (maks 15, dari {}):\n",
                    rows.len()
                ));
                for row in &rows {
                    body.push_str(row);
                    body.push('\n');
                }
                body.push_str(&format!(
                    "- Jumlah tautan item `/id/eprint/`: {}\n",
                    item_rows(&ctx.base, &doc, 400).len()
                ));
                if let Some(sub) = first_sub_link(&ctx.base, &doc, path) {
                    summary
                        .highlights
                        .push(format!("sub-halaman {nama} pertama: {sub}"));
                }
                indices.push((nama, path, fetched.body));
            }
            Err(err) => body.push_str(&format!("- Gagal: {err}\n")),
        }
    }

    body.push_str(&section("Detail tahun (pola `/view/year/<tahun>.html`)"));
    for tahun in ["2026", "2025"] {
        let url = format!("{}/view/year/{tahun}.html", ctx.base);
        match client.get(&url) {
            Ok(fetched) => {
                let doc = parse(&fetched.body);
                let rows = item_rows(&ctx.base, &doc, 8);
                let lewat = fetched.body.contains("exceeded system limits");
                body.push_str(&format!(
                    "### {}\n\n- Status: {} · Judul: {}\n- Tautan item (maks 8, dari {}): {}\n- Mengandung \"exceeded system limits\": {lewat}\n- Mengandung `search_offset`: {}\n",
                    safe_url(&url),
                    fetched.status,
                    page_title(&doc),
                    item_rows(&ctx.base, &doc, 400).len(),
                    if rows.is_empty() { "TIDAK ADA".to_string() } else { "ada".to_string() },
                    fetched.body.contains("search_offset")
                ));
                for row in &rows {
                    body.push_str(row);
                    body.push('\n');
                }
                if lewat {
                    if let Some(snippet) =
                        context_around(&fetched.body, "exceeded system limits", 260)
                    {
                        body.push_str(&format!("- Konteks: `{snippet}`\n"));
                    }
                    summary.highlights.push(format!(
                        "view tahun {tahun} melebihi batas server (2000) — perlu strategi lain"
                    ));
                }
            }
            Err(err) => body.push_str(&format!("- Gagal {}: {err}\n", safe_url(&url))),
        }
    }

    body.push_str(&section("Sub-halaman view pertama (subjek/divisi/penulis)"));
    for (nama, path, index_body) in indices.into_iter().filter(|(n, _, _)| *n != "tahun") {
        let doc = parse(&index_body);
        let Some(sub) = first_sub_link(&ctx.base, &doc, path) else {
            body.push_str(&format!("- `{nama}`: sub-halaman tidak terdeteksi\n"));
            continue;
        };
        match client.get(&sub) {
            Ok(sub_page) => {
                let sub_doc = parse(&sub_page.body);
                let rows = item_rows(&ctx.base, &sub_doc, 8);
                body.push_str(&format!(
                    "### {nama} → `{sub}`\n\n- Status: {} · Judul: {}\n- Tautan item (maks 8, dari {}): {}\n",
                    sub_page.status,
                    page_title(&sub_doc),
                    item_rows(&ctx.base, &sub_doc, 400).len(),
                    if rows.is_empty() { "TIDAK ADA".to_string() } else { "ada".to_string() }
                ));
                for row in &rows {
                    body.push_str(row);
                    body.push('\n');
                }
            }
            Err(err) => body.push_str(&format!("- Gagal {sub}: {err}\n")),
        }
    }

    write_report(ctx, "10-browse-views.md", &body)?;
    summary.files.push("10-browse-views.md".to_string());
    Ok(())
}

fn inspect_home(ctx: &Ctx, client: &mut InspectClient, summary: &mut RunSummary) -> Result<()> {
    let mut body = report_header(ctx, "11 — Struktur beranda + RSS terbaru");
    let home = client.get(&format!("{}/", ctx.base))?;
    let doc = parse(&home.body);
    body.push_str(&format!(
        "- Status: {} · Judul: {}\n",
        home.status,
        page_title(&doc)
    ));

    for (label, needle) in [
        ("Latest Collections", "Latest Collections"),
        ("Top Downloaded Items", "Top Downloaded Items"),
        ("Top Authors", "Top Authors"),
    ] {
        body.push_str(&section(label));
        if let Some(snippet) = context_around(&home.body, needle, 700) {
            body.push_str(&format!("```html\n{snippet}\n```\n"));
        } else {
            body.push_str("- pola tidak ditemukan\n");
        }
    }

    body.push_str(&section("Tautan item di beranda (maks 25)"));
    for row in item_rows(&ctx.base, &doc, 25) {
        body.push_str(&row);
        body.push('\n');
    }
    body.push_str(&section(
        "Tautan penulis (`view/creators`) di beranda (maks 12)",
    ));
    for row in view_rows(&ctx.base, &doc, "view/creators", 12) {
        body.push_str(&row);
        body.push('\n');
    }

    body.push_str(&section("RSS2 `/cgi/latest_tool?output=RSS2`"));
    match client.get(&format!("{}/cgi/latest_tool?output=RSS2", ctx.base)) {
        Ok(rss) => {
            body.push_str(&format!(
                "- Status: {} · Tipe: {}\n",
                rss.status,
                rss.content_type.as_deref().unwrap_or("-")
            ));
            let rows = rss_rows(&rss.body, 8);
            body.push_str(&format!(
                "- Item (maks 8, dari {}):\n",
                rss_rows(&rss.body, 200).len()
            ));
            for row in &rows {
                body.push_str(row);
                body.push('\n');
            }
            if rows.is_empty() {
                summary
                    .highlights
                    .push("RSS2: tidak ada item terparse".to_string());
            }
        }
        Err(err) => body.push_str(&format!("- Gagal: {err}\n")),
    }

    write_report(ctx, "11-browse-home.md", &body)?;
    summary.files.push("11-browse-home.md".to_string());
    Ok(())
}

fn inspect_search(ctx: &Ctx, client: &mut InspectClient, summary: &mut RunSummary) -> Result<()> {
    let mut body = report_header(ctx, "12 — Struktur hasil pencarian");
    let url = format!(
        "{}/cgi/search/archive/simple?screen=Search&dataset=archive&q=uji&order=-date",
        ctx.base
    );
    match client.get(&url) {
        Ok(fetched) => {
            let doc = parse(&fetched.body);
            let total = item_rows(&ctx.base, &doc, 400).len();
            body.push_str(&format!(
                "- Status: {} · Judul: {}\n- Jumlah tautan item: {total}\n",
                fetched.status,
                page_title(&doc)
            ));
            body.push_str(&section("Baris hasil (maks 12)"));
            for row in item_rows(&ctx.base, &doc, 12) {
                body.push_str(&row);
                body.push('\n');
            }
            body.push_str(&section("Tautan paginasi `search_offset` (maks 5)"));
            match links(&doc, "a[href*='search_offset']", 5) {
                Ok(found) if found.is_empty() => body.push_str("- tidak ada\n"),
                Ok(found) => {
                    for l in found {
                        body.push_str(&format!(
                            "- `{}`\n",
                            safe_url(&absolutize(&ctx.base, &l.href))
                        ));
                    }
                }
                Err(_) => body.push_str("- gagal membaca\n"),
            }
            body.push_str(&section("Tautan pengurutan `order=` (maks 5)"));
            match links(&doc, "a[href*='order=']", 5) {
                Ok(found) => {
                    for l in found {
                        body.push_str(&format!(
                            "- {} → `{}`\n",
                            clip(&squash(&l.text), 60),
                            safe_url(&absolutize(&ctx.base, &l.href))
                        ));
                    }
                }
                Err(_) => body.push_str("- gagal membaca\n"),
            }
            summary
                .highlights
                .push(format!("pencarian uji: {total} tautan item"));
        }
        Err(err) => body.push_str(&format!("- Gagal: {err}\n")),
    }
    write_report(ctx, "12-browse-search.md", &body)?;
    summary.files.push("12-browse-search.md".to_string());
    Ok(())
}

fn inspect_item(ctx: &Ctx, client: &mut InspectClient, summary: &mut RunSummary) -> Result<()> {
    let mut body = report_header(ctx, "13 — Struktur halaman item (meta + berkas)");
    let url = format!("{}/id/eprint/1/", ctx.base);
    match client.get(&url) {
        Ok(fetched) => {
            let doc = parse(&fetched.body);
            body.push_str(&format!(
                "- Status: {} · URL akhir: `{}`\n- Judul: {}\n",
                fetched.status,
                safe_url(&fetched.url),
                page_title(&doc)
            ));
            body.push_str(&section("Semua `<meta name/content>` (maks 50)"));
            let Ok(meta_sel) = sel("meta[name]") else {
                body.push_str("- selector gagal\n");
                write_report(ctx, "13-browse-item.md", &body)?;
                summary.files.push("13-browse-item.md".to_string());
                return Ok(());
            };
            let mut metas = 0usize;
            for el in doc.select(&meta_sel).take(50) {
                let name = el.value().attr("name").unwrap_or_default();
                let content = el.value().attr("content").unwrap_or_default();
                if name.is_empty() {
                    continue;
                }
                metas += 1;
                body.push_str(&format!(
                    "- `{}` = {}\n",
                    clip(name, 60),
                    clip(content, 140)
                ));
            }
            if metas == 0 {
                body.push_str("- tidak ada meta\n");
            }
            body.push_str(&section("Tautan berkas pada halaman (maks 10)"));
            match links(&doc, "a[href*='/id/eprint/1/']", 40) {
                Ok(found) => {
                    for l in found.into_iter().take(10) {
                        body.push_str(&format!(
                            "- {} → `{}`\n",
                            clip(&squash(&l.text), 70),
                            safe_url(&absolutize(&ctx.base, &l.href))
                        ));
                    }
                }
                Err(_) => body.push_str("- gagal membaca\n"),
            }
            body.push_str(&section("Tautan topik/penulis/tahun (maks 8 tiap jenis)"));
            for pat in [
                "view/subjects",
                "view/creators",
                "view/year",
                "view/divisions",
            ] {
                body.push_str(&format!("- `{pat}`:\n"));
                for row in view_rows(&ctx.base, &doc, pat, 8) {
                    body.push_str(&row);
                    body.push('\n');
                }
            }
            body.push_str(&section("Kutipan (konteks \"Citation\"/\"How to cite\")"));
            let kutip = context_around(&fetched.body, "Citation", 500)
                .or_else(|| context_around(&fetched.body, "How to cite", 500));
            match kutip {
                Some(snippet) => body.push_str(&format!("```html\n{snippet}\n```\n")),
                None => body.push_str("- tidak ditemukan\n"),
            }
            summary
                .highlights
                .push(format!("item 1: {metas} meta, berkas terlihat"));
        }
        Err(err) => body.push_str(&format!("- Gagal: {err}\n")),
    }
    write_report(ctx, "13-browse-item.md", &body)?;
    summary.files.push("13-browse-item.md".to_string());
    Ok(())
}

fn inspect_download(ctx: &Ctx, client: &mut InspectClient, summary: &mut RunSummary) -> Result<()> {
    let mut body = report_header(ctx, "14 — Probe unduhan berkas contoh (GET)");
    let files = [
        "/id/eprint/1/1/01-Panduan-Mendaftar-Akun-di-RAMA-Unimal.pdf",
        "/id/eprint/1/2/02-Panduan-Unggah-Mandiri-di-RAMA.pdf",
    ];
    for path in files {
        let url = format!("{}{}", ctx.base, path);
        body.push_str(&section(path));
        match client.get(&url) {
            Ok(fetched) => {
                let awal: String = fetched.body.chars().take(20).collect();
                let pdf = fetched.body.starts_with("%PDF");
                body.push_str(&format!(
                    "- Status: {} · Tipe: {} · Lokasi: {}\n- Awal badan (20 karakter): {:?}\n- Diawali `%PDF`: {pdf}\n",
                    fetched.status,
                    fetched.content_type.as_deref().unwrap_or("-"),
                    fetched.location.as_deref().map(safe_url).unwrap_or_else(|| "-".to_string()),
                    awal
                ));
                summary.highlights.push(format!(
                    "{} → status {} · %PDF={pdf}",
                    path.rsplit('/').next().unwrap_or(path),
                    fetched.status
                ));
            }
            Err(err) => body.push_str(&format!("- Gagal: {err}\n")),
        }
    }
    write_report(ctx, "14-browse-download.md", &body)?;
    summary.files.push("14-browse-download.md".to_string());
    Ok(())
}

/// Blok `<script>` inline yang memuat pola AJAX (endpoint tersembunyi di
/// JavaScript — bagian utama halaman RAMA dimuat via `Ajax.Updater`).
fn script_blocks(doc: &Html, limit: usize) -> Vec<String> {
    let Ok(selector) = sel("script") else {
        return Vec::new();
    };
    doc.select(&selector)
        .filter_map(|el| {
            let teks = el.text().collect::<String>();
            let kunci = ["Ajax", "EPJS", "Updater", "stats", "latest_tool"];
            if kunci.iter().any(|k| teks.contains(k)) {
                Some(clip(&squash(&teks), 900))
            } else {
                None
            }
        })
        .take(limit)
        .collect()
}

/// Hitung kemunculan pola dalam badan teks.
fn jumlah(badan: &str, pola: &str) -> usize {
    badan.matches(pola).count()
}

/// Ganti penanda pembuka dokumen web (doctype/html-open) dengan `[HTML]`
/// — gerbang PII melarang HTML mentah di laporan.
fn bersih_html(badan: &str) -> String {
    rx(r"(?i)<!doctype\s+html|<html[\s>]")
        .map(|re| re.replace_all(badan, "[HTML]").into_owned())
        .unwrap_or_else(|| badan.to_string())
}

fn inspect_ajax(ctx: &Ctx, client: &mut InspectClient, summary: &mut RunSummary) -> Result<()> {
    let mut body = report_header(ctx, "15 — Endpoint AJAX + kandidat data");

    body.push_str(&section("Skrip AJAX pada beranda"));
    let home = client.get(&format!("{}/", ctx.base))?;
    let home_doc = parse(&home.body);
    for blok in script_blocks(&home_doc, 6) {
        body.push_str(&format!("```js\n{blok}\n```\n"));
    }

    for (nama, path) in [
        ("tahun", "/view/year/"),
        ("subjek", "/view/subjects/"),
        ("divisi", "/view/divisions/"),
        ("penulis", "/view/creators/"),
    ] {
        body.push_str(&section(&format!(
            "Skrip AJAX + semua tautan indeks `{nama}`"
        )));
        match client.get(&format!("{}{}", ctx.base, path)) {
            Ok(fetched) => {
                let doc = parse(&fetched.body);
                for blok in script_blocks(&doc, 4) {
                    body.push_str(&format!("```js\n{blok}\n```\n"));
                }
                body.push_str(&format!(
                    "\n- Semua tautan `a[href]` (maks 25, dari {}):\n",
                    links(&doc, "a[href]", 500)?.len()
                ));
                for l in links(&doc, "a[href]", 25)? {
                    body.push_str(&format!(
                        "- {} → `{}`\n",
                        clip(&squash(&l.text), 60),
                        safe_url(&absolutize(&ctx.base, &l.href))
                    ));
                }
            }
            Err(err) => body.push_str(&format!("- Gagal {path}: {err}\n")),
        }
    }

    body.push_str(&section("Tautan indeks penulis posisi 26-60"));
    match client.get(&format!("{}/view/creators/", ctx.base)) {
        Ok(fetched) => {
            let doc = parse(&fetched.body);
            let semua = links(&doc, "a[href]", 80)?;
            for l in semua.into_iter().skip(25).take(35) {
                body.push_str(&format!(
                    "- {} → `{}`\n",
                    clip(&squash(&l.text), 60),
                    safe_url(&absolutize(&ctx.base, &l.href))
                ));
            }
        }
        Err(err) => body.push_str(&format!("- Gagal: {err}\n")),
    }

    body.push_str(&section(
        "Semua tautan `/2026.html` (maks 40 — pola paginasi)",
    ));
    match client.get(&format!("{}/2026.html", ctx.base)) {
        Ok(fetched) => {
            let doc = parse(&fetched.body);
            for l in links(&doc, "a[href]", 40)? {
                body.push_str(&format!(
                    "- {} → `{}`\n",
                    clip(&squash(&l.text), 60),
                    safe_url(&absolutize(&ctx.base, &l.href))
                ));
            }
        }
        Err(err) => body.push_str(&format!("- Gagal: {err}\n")),
    }

    body.push_str(&section(
        "Tautan `/view/divisions/EKP/` + sub-halaman pertama",
    ));
    match client.get(&format!("{}/view/divisions/EKP/", ctx.base)) {
        Ok(fetched) => {
            let doc = parse(&fetched.body);
            let semua = links(&doc, "a[href]", 60)?;
            for l in &semua {
                body.push_str(&format!(
                    "- {} → `{}`\n",
                    clip(&squash(&l.text), 60),
                    safe_url(&absolutize(&ctx.base, &l.href))
                ));
            }
            let sub = semua
                .iter()
                .map(|l| safe_url(&absolutize(&ctx.base, &l.href)))
                .find(|h| h.contains("/view/divisions/EKP/") && h.ends_with(".html"));
            if let Some(sub) = sub {
                body.push_str(&format!("\n- Sub: `{sub}`\n"));
                match client.get(&sub) {
                    Ok(hal) => {
                        let hdoc = parse(&hal.body);
                        body.push_str(&format!(
                            "- Status: {} · Judul: {} · tautan eprint: {}\n",
                            hal.status,
                            page_title(&hdoc),
                            item_rows(&ctx.base, &hdoc, 400).len()
                        ));
                        for row in item_rows(&ctx.base, &hdoc, 6) {
                            body.push_str(&row);
                            body.push('\n');
                        }
                    }
                    Err(err) => body.push_str(&format!("- Gagal sub: {err}\n")),
                }
            } else {
                body.push_str("\n- sub-halaman tahun tidak terdeteksi\n");
            }
        }
        Err(err) => body.push_str(&format!("- Gagal: {err}\n")),
    }

    body.push_str(&section("Kandidat endpoint data (GET)"));
    let kandidat = [
        (
            "fplatest (fragment terbaru)",
            "/cgi/latest_tool?mode=fplatest&mainonly=yes",
        ),
        (
            "stats top items (unduhan)",
            "/cgi/stats/get?datatype=downloads&top=items&view=Table&limit=10&range=_ALL_",
        ),
        (
            "stats top authors",
            "/cgi/stats/get?datatype=downloads&top=authors&view=Table&limit=10&range=_ALL_",
        ),
        (
            "exportview RSS tahun 2026",
            "/cgi/exportview/year/2026/RSS2/2026.xml",
        ),
        ("subjek T1 (halaman detail)", "/view/subjects/T1.html"),
        (
            "ekspor JSON item 1",
            "/cgi/export/eprint/1/JSON/rama_unimal-eprint-1.json",
        ),
        (
            "stats unduhan (top=eprint)",
            "/cgi/stats/get?datatype=downloads&top=eprint&view=Table&limit=10&range=_ALL_",
        ),
        ("penulis huruf B", "/index.B.html"),
        ("divisi EKP", "/EKP/"),
        ("tahun 2026 (akar)", "/2026.html"),
        ("penulis view/B", "/view/creators/B.html"),
        ("divisi view/EKP", "/view/divisions/EKP.html"),
        ("penulis ter-encode", "/AAFIA=3AAAFIA=3A=3A.html"),
        ("divisi root", "/divisions/"),
        ("divisi root EKP", "/divisions/EKP.html"),
        ("divisi view EKP slash", "/view/divisions/EKP/"),
        ("divisi Antropologi", "/view/divisions/Antropologi/"),
        (
            "penulis view encoded html",
            "/view/creators/AAFIA=3AAAFIA=3A=3A.html",
        ),
        (
            "penulis view encoded slash",
            "/view/creators/AAFIA=3AAAFIA=3A=3A/",
        ),
        (
            "cari AAFIA",
            "/cgi/search/archive/simple?screen=Search&dataset=archive&q=AAFIA",
        ),
        ("divisi EKP tahun 2026", "/view/divisions/EKP/2026.html"),
        (
            "exportview subjek T1",
            "/cgi/exportview/subjects/T1/RSS2/T1.xml",
        ),
    ];
    for (label, path) in kandidat {
        let url = format!("{}{}", ctx.base, path);
        body.push_str(&format!("### {label}\n\n- `{path}`\n"));
        match client.get(&url) {
            Ok(fetched) => {
                let item = jumlah(&fetched.body, "<item>");
                let eprint = jumlah(&fetched.body, "/id/eprint/");
                let offset = jumlah(&fetched.body, "search_offset");
                let json = fetched
                    .content_type
                    .as_deref()
                    .unwrap_or("")
                    .contains("json");
                body.push_str(&format!(
                    "- Status: {} · Tipe: {} · Panjang: {}\n",
                    fetched.status,
                    fetched.content_type.as_deref().unwrap_or("-"),
                    fetched.body.len()
                ));
                body.push_str(&format!(
                    "- `<item>`: {item} · tautan eprint: {eprint} · search_offset: {offset}\n"
                ));
                if json {
                    if let Ok(value) = serde_json::from_str::<serde_json::Value>(&fetched.body) {
                        let bentuk = crate::extract::json_shape(&value, 3, 12);
                        body.push_str(&format!("- Bentuk JSON: `{bentuk}`\n"));
                    } else {
                        body.push_str("- JSON gagal diparse\n");
                    }
                }
                body.push_str(&format!(
                    "- Cuplikan: `{}`\n",
                    clip(&squash(&bersih_html(&fetched.body)), 400)
                ));
                summary.highlights.push(format!(
                    "{label} → status {} · item {item} · eprint {eprint}",
                    fetched.status
                ));
            }
            Err(err) => body.push_str(&format!("- Gagal: {err}\n")),
        }
    }

    write_report(ctx, "15-browse-ajax.md", &body)?;
    summary.files.push("15-browse-ajax.md".to_string());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rss_rows_memecah_item_rss() {
        let xml = r#"<?xml version="1.0"?>
        <rss version="2.0"><channel>
        <item>
          <title>Judul Satu</title>
          <link>https://rama.unimal.ac.id/id/eprint/10/</link>
          <pubDate>Thu, 10 Dec 2026 00:00:00 +0000</pubDate>
          <dc:creator><![CDATA[Penulis A]]></dc:creator>
        </item>
        <item>
          <title>Judul Dua</title>
          <link>https://rama.unimal.ac.id/id/eprint/11/</link>
          <pubDate>Wed, 09 Dec 2026 00:00:00 +0000</pubDate>
          <dc:creator>Penulis B</dc:creator>
        </item>
        </channel></rss>"#;
        let rows = rss_rows(xml, 8);
        assert_eq!(rows.len(), 2);
        assert!(rows[0].contains("Judul Satu"));
        assert!(rows[0].contains("Penulis A"));
        assert!(rows[1].contains("/id/eprint/11/"));
    }

    #[test]
    fn option_rows_membaca_value_dan_teks() {
        let html = r#"<div>
          <select name="year">
            <option value="2026">2026 (500)</option>
            <option value="2025">2025 (400)</option>
          </select></div>"#;
        let rows = option_rows(&parse(html));
        assert_eq!(rows.len(), 2);
        assert!(rows[0].contains("`2026`"));
        assert!(rows[0].contains("2026 (500)"));
    }

    #[test]
    fn clean_xml_text_membuang_tag_dan_cdata() {
        assert_eq!(clean_xml_text("<![CDATA[<b>Tebal</b>]]>"), "Tebal");
        assert_eq!(clean_xml_text("Polos <i>italic</i>"), "Polos italic");
    }

    #[test]
    fn first_sub_link_melewati_indeks() {
        let html = r#"<div>
          <a href="/view/subjects/">Indeks</a>
          <a href="/view/subjects/TA">Teknik</a>
        </div>"#;
        let sub = first_sub_link("https://rama.unimal.ac.id", &parse(html), "/view/subjects/");
        assert_eq!(
            sub.as_deref(),
            Some("https://rama.unimal.ac.id/view/subjects/TA")
        );
    }
}
