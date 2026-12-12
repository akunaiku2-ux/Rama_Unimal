//! Inspeksi publik (baca-saja): robots, beranda + endpoint AJAX, view,
//! pencarian, OAI-PMH, ekspor, halaman item + berkas, dan halaman login
//! (tampilan anonim). Setiap laporan melewati sanitisasi sebelum ditulis.

use regex::Regex;
use scraper::Html;

use crate::client::{InspectClient, MethodPolicy};
use crate::error::Result;
use crate::extract::{
    absolutize, cgi_urls_in_page, clip, context_around, count_item_links, forms, headings,
    json_shape, links, meta_contents, re, sel,
};
use crate::{ua, write_report, Ctx, RunSummary};

pub fn run(ctx: &Ctx) -> Result<RunSummary> {
    let mut client = InspectClient::new(MethodPolicy::ReadOnly, &ua(ctx), ctx.budget)?;
    let mut summary = RunSummary::default();

    inspect_robots(ctx, &mut client, &mut summary)?;
    let home_body = inspect_home(ctx, &mut client, &mut summary)?;
    inspect_views(ctx, &mut client, &mut summary)?;
    inspect_search(ctx, &mut client, &mut summary)?;
    inspect_oai(ctx, &mut client, &mut summary)?;
    inspect_item_and_exports(ctx, &mut client, &mut summary, &home_body)?;
    inspect_login_page(ctx, &mut client, &mut summary, &home_body)?;

    summary.requests = client.used();
    Ok(summary)
}

fn get_ok(client: &mut InspectClient, url: &str) -> Result<crate::client::Fetched> {
    client.get(url)
}

/// Judul dokumen (`<title>`) — bukti identitas halaman yang sebenarnya.
fn page_title(doc: &Html) -> String {
    match sel("title") {
        Ok(selector) => doc
            .select(&selector)
            .next()
            .map(|el| clip(&el.text().collect::<String>(), 120))
            .unwrap_or_default(),
        Err(_) => String::new(),
    }
}

fn inspect_robots(ctx: &Ctx, client: &mut InspectClient, summary: &mut RunSummary) -> Result<()> {
    let url = format!("{}/robots.txt", ctx.base);
    let fetched = get_ok(client, &url)?;
    let mut body = crate::report_header(ctx, "00 — robots.txt");
    body.push_str(&format!("- Status: {}\n", fetched.status));
    if fetched.not_modified {
        body.push_str("- Kondisi: 304 (konten tidak berubah sejak permintaan sebelumnya)\n");
    }
    body.push_str(&format!("\n```\n{}\n```\n", fetched.body.trim()));
    body.push_str("\nCatatan: keputusan pemilik untuk menginspeksi jalur `/cgi/` tercatat di `docs/DECISION_LOG.md` (D-014); batas kecepatan tetap berlaku.\n");
    write_report(ctx, "00-robots.md", &body)?;
    summary.files.push("00-robots.md".to_string());
    Ok(())
}

fn inspect_home(ctx: &Ctx, client: &mut InspectClient, summary: &mut RunSummary) -> Result<String> {
    let url = format!("{}/", ctx.base);
    let fetched = get_ok(client, &url)?;
    let body_html = fetched.body.clone();
    let doc = Html::parse_document(&body_html);

    let mut report = crate::report_header(ctx, "01 — Beranda dan endpoint AJAX");
    report.push_str(&format!(
        "- Status: {} · Judul: {}\n",
        fetched.status,
        headings(&doc, 1)
            .map(|h| h.first().cloned().unwrap_or_default())
            .unwrap_or_default()
    ));

    report.push_str("\n## Judul bagian (h1–h3)\n\n");
    for heading in headings(&doc, 25)? {
        report.push_str(&format!("- {heading}\n"));
    }

    report.push_str("\n## Tautan navigasi utama\n\n");
    for link in links(&doc, "a[href]", 60)? {
        if link.href.starts_with('/') || link.href.contains(&ctx.base) {
            report.push_str(&format!("- {} → `{}`\n", link.text, link.href));
        }
    }

    report.push_str("\n## Feed (rel=alternate)\n\n");
    let alternates = links(&doc, "link[rel~='alternate']", 10)?;
    if alternates.is_empty() {
        report.push_str("- tidak ada\n");
    }
    for alt in &alternates {
        report.push_str(&format!("- `{}`\n", alt.href));
    }

    report.push_str("\n## Kandidat endpoint AJAX (ditemukan di HTML/skrip)\n\n");
    let candidates = cgi_urls_in_page(&body_html, 12);
    if candidates.is_empty() {
        report.push_str("- tidak ditemukan pola `/cgi/…` di dalam skrip/atribut halaman\n");
    }
    summary
        .highlights
        .push(format!("kandidat AJAX: {}", candidates.len()));

    for candidate in &candidates {
        let full = absolutize(&ctx.base, candidate);
        match get_ok(client, &full) {
            Ok(response) => {
                let shape = if response.is_json() {
                    match serde_json::from_str::<serde_json::Value>(&response.body) {
                        Ok(value) => format!("JSON:\n```\n{}\n```", json_shape(&value, 2, 12)),
                        Err(_) => "bertipe JSON tetapi tidak terurai".to_string(),
                    }
                } else if response.is_html() {
                    let sub = Html::parse_document(&response.body);
                    format!("HTML · judul bagian: {}", headings(&sub, 6)?.join(" | "))
                } else {
                    format!(
                        "konten lain ({})",
                        response.content_type.as_deref().unwrap_or("tanpa-tipe")
                    )
                };
                report.push_str(&format!(
                    "\n### `{candidate}`\n\n- Status: {} · URL akhir: `{}` · Tipe: {}\n- {}\n",
                    response.status,
                    response.url,
                    response.content_type.as_deref().unwrap_or("-"),
                    shape
                ));
            }
            Err(err) => {
                report.push_str(&format!("\n### `{candidate}`\n\n- Gagal: {err}\n"));
            }
        }
    }

    write_report(ctx, "01-home.md", &report)?;
    summary.files.push("01-home.md".to_string());
    Ok(body_html)
}

fn inspect_views(ctx: &Ctx, client: &mut InspectClient, summary: &mut RunSummary) -> Result<()> {
    let mut report =
        crate::report_header(ctx, "03 — View katalog (divisions/year/subjects/authors)");
    let paths = [
        "/view/divisions/",
        "/view/year/",
        "/view/subjects/",
        "/view/authors",
        "/view/creators/",
    ];
    let mut detail_urls: Vec<String> = Vec::new();
    let mut browse_candidates: Vec<String> = Vec::new();
    let mut script_srcs: Vec<String> = Vec::new();

    for path in paths {
        let url = format!("{}{}", ctx.base, path);
        match get_ok(client, &url) {
            Ok(response) => {
                let doc = Html::parse_document(&response.body);
                let items = count_item_links(&doc);
                // Selector bertarget: href bisa absolut dan widget di setiap
                // halaman membuat pemindaian "a[href]" umum kehabisan batas.
                let pat = path.trim_matches('/');
                let matches = links(&doc, &format!("a[href*='{pat}']"), 300)?;
                let categories = matches.len();
                report.push_str(&format!(
                    "\n## `{path}`\n\n- Status: {} · URL akhir: `{}`\n- Judul dokumen: {}\n- Judul bagian pertama: {}\n- Tautan item `/id/eprint/`: {items}\n- Tautan sub-kategori terdeteksi: {categories}\n- Diagnostik badan: panjang {} · mengandung \"Please select\": {} · mengandung pola \"{pat}/20\": {}\n",
                    response.status,
                    response.url,
                    page_title(&doc),
                    headings(&doc, 1)?.first().cloned().unwrap_or_default(),
                    response.body.len(),
                    response.body.contains("Please select"),
                    response.body.contains(&format!("{pat}/20")),
                ));
                for candidate in cgi_urls_in_page(&response.body, 8) {
                    if !browse_candidates.iter().any(|c| *c == candidate) {
                        browse_candidates.push(candidate);
                    }
                }
                for src in links(&doc, "script[src]", 8)? {
                    let clean = src
                        .href
                        .split(['?', '#'])
                        .next()
                        .unwrap_or_default()
                        .to_string();
                    if !clean.is_empty() && !script_srcs.contains(&clean) {
                        script_srcs.push(clean);
                    }
                }
                // Sub-halaman nyata: segmen tambahan setelah pola path
                // (mis. /view/year/2027.html); tautan nav ke diri sendiri
                // (akhiran "/") dikesampingkan.
                if detail_urls.len() < 5 {
                    let needle = format!("/{pat}");
                    let subs: Vec<String> = matches
                        .iter()
                        .filter_map(|l| {
                            let clean = l.href.split(['?', '#']).next().unwrap_or_default();
                            let idx = clean.find(&needle)?;
                            let rest = clean[idx + needle.len()..].trim_start_matches('/');
                            if rest.is_empty() {
                                None
                            } else {
                                Some(absolutize(&ctx.base, clean))
                            }
                        })
                        .take(1)
                        .collect();
                    detail_urls.extend(subs);
                }
            }
            Err(err) => report.push_str(&format!("\n## `{path}`\n\n- Gagal: {err}\n")),
        }
    }

    // Daftar pada cangkang index year/divisions/subjects tampak dimuat JS;
    // halaman detail tahun pola baku EPrints tetap dicoba langsung.
    report.push_str("\n## Detail tahun (pola baku `/view/year/<tahun>.html`)\n");
    for year in ["2026", "2025"] {
        let url = format!("{}/view/year/{year}.html", ctx.base);
        let Ok(response) = get_ok(client, &url) else {
            continue;
        };
        let doc = Html::parse_document(&response.body);
        let items = count_item_links(&doc);
        let has_offset = response.body.contains("search_offset");
        let cap_context = context_around(&response.body, "2000", 90);
        report.push_str(&format!(
            "\n### {}\n\n- Status: {} · Judul dokumen: {}\n- Panjang badan: {}\n- Jumlah tautan item: {items}\n- Mengandung `search_offset`: {has_offset}\n- Konteks pola \"2000\": {}\n",
            response.url,
            response.status,
            page_title(&doc),
            response.body.len(),
            cap_context
                .map(|c| format!("`{c}`"))
                .unwrap_or_else(|| "tidak ditemukan".to_string()),
        ));
    }

    report.push_str("\n## Skrip pada cangkang index\n\n");
    if script_srcs.is_empty() {
        report.push_str("- tidak ada `<script src>` terdeteksi\n");
    }
    for src in &script_srcs {
        report.push_str(&format!("- `{src}`\n"));
    }

    report.push_str("\n## Kandidat endpoint browse (dari skrip cangkang)\n");
    for candidate in browse_candidates.iter().take(3) {
        let full = absolutize(&ctx.base, candidate);
        match get_ok(client, &full) {
            Ok(response) => {
                let shape = if response.is_json() {
                    match serde_json::from_str::<serde_json::Value>(&response.body) {
                        Ok(value) => format!("JSON:\n```\n{}\n```", json_shape(&value, 2, 10)),
                        Err(_) => "bukan JSON valid".to_string(),
                    }
                } else if response.is_html() {
                    let sub = Html::parse_document(&response.body);
                    format!("HTML · judul: {}", page_title(&sub))
                } else {
                    format!(
                        "konten lain ({})",
                        response.content_type.as_deref().unwrap_or("-")
                    )
                };
                report.push_str(&format!(
                    "\n### `{candidate}`\n\n- Status: {} · URL akhir: `{}` · Panjang: {}\n- {}\n",
                    response.status,
                    response.url,
                    response.body.len(),
                    shape
                ));
            }
            Err(err) => report.push_str(&format!("\n### `{candidate}`\n\n- Gagal: {err}\n")),
        }
    }

    report.push_str("\n## Detail sub-halaman (jumlah entri + indikator batas)\n");
    for url in detail_urls {
        let Ok(response) = get_ok(client, &url) else {
            continue;
        };
        let doc = Html::parse_document(&response.body);
        let items = count_item_links(&doc);
        let has_offset = response.body.contains("search_offset");
        let cap_context = context_around(&response.body, "2000", 90);
        report.push_str(&format!(
            "\n### {}\n\n- Status: {} · Judul dokumen: {}\n- Jumlah tautan item: {items}\n- Mengandung `search_offset`: {has_offset}\n- Konteks pola \"2000\": {}\n",
            response.url,
            response.status,
            page_title(&doc),
            cap_context
                .map(|c| format!("`{c}`"))
                .unwrap_or_else(|| "tidak ditemukan".to_string()),
        ));
    }

    write_report(ctx, "03-views.md", &report)?;
    summary.files.push("03-views.md".to_string());
    Ok(())
}

fn inspect_search(ctx: &Ctx, client: &mut InspectClient, summary: &mut RunSummary) -> Result<()> {
    let mut report = crate::report_header(ctx, "02 — Pencarian sederhana dan lanjutan");

    // Pencarian sederhana: struktur form + satu permintaan uji minimal.
    let simple_url = format!("{}/cgi/search/simple", ctx.base);
    let simple = get_ok(client, &simple_url)?;
    let doc = Html::parse_document(&simple.body);
    report.push_str(&format!(
        "\n## `/cgi/search/simple` (status {})\n\n",
        simple.status
    ));
    for form in forms(&doc)? {
        report.push_str(&format!(
            "- Form: action=`{}` method={}\n",
            form.action, form.method
        ));
        for field in &form.fields {
            report.push_str(&format!(
                "  - `<{} name=\"{}\" type=\"{}\">`{}\n",
                field.tag,
                field.name,
                field.kind,
                field
                    .value
                    .as_ref()
                    .map(|v| format!(" value=`{v}`"))
                    .unwrap_or_default()
            ));
        }
        if form.method == "get" {
            if let Some(target) = form
                .fields
                .iter()
                .find(|f| f.tag == "input" && f.kind != "hidden" && f.kind != "submit")
            {
                let mut pairs: Vec<(&str, String)> = Vec::new();
                for field in &form.fields {
                    if let Some(value) = &field.value {
                        pairs.push((field.name.as_str(), value.clone()));
                    }
                }
                pairs.push((target.name.as_str(), "uji".to_string()));
                let query = crate::client::form_encode(&pairs);
                let action = absolutize(&ctx.base, &form.action);
                let test_url = if action.contains('?') {
                    format!("{action}&{query}")
                } else {
                    format!("{action}?{query}")
                };
                if let Ok(results) = get_ok(client, &test_url) {
                    let results_doc = Html::parse_document(&results.body);
                    let found = count_item_links(&results_doc);
                    let offset = results.body.contains("search_offset");
                    report.push_str(&format!(
                        "\n- Permintaan uji GET (`{}`): status {} · tautan item: {found} · `search_offset`: {offset}\n",
                        results.url, results.status
                    ));
                }
            }
        }
    }

    // Pencarian lanjutan: daftar lengkap nama field + keberadaan search_offset.
    let advanced_url = format!("{}/cgi/search/advanced", ctx.base);
    let advanced = get_ok(client, &advanced_url)?;
    let adv_doc = Html::parse_document(&advanced.body);
    report.push_str(&format!(
        "\n## `/cgi/search/advanced` (status {})\n\n",
        advanced.status
    ));
    for form in forms(&adv_doc)? {
        report.push_str(&format!(
            "- Form: action=`{}` method={}\n",
            form.action, form.method
        ));
        for field in &form.fields {
            report.push_str(&format!(
                "  - `<{} name=\"{}\" type=\"{}\">`{}\n",
                field.tag,
                field.name,
                field.kind,
                field
                    .value
                    .as_ref()
                    .map(|v| format!(" value=`{v}`"))
                    .unwrap_or_default()
            ));
        }
    }
    report.push_str(&format!(
        "\n- Halaman mengandung pola `search_offset`: {}\n",
        advanced.body.contains("search_offset")
    ));
    if let Some(ctx2000) = context_around(&advanced.body, "2000", 60) {
        report.push_str(&format!("- Konteks \"2000\" di halaman: `{ctx2000}`\n"));
    }

    write_report(ctx, "02-search.md", &report)?;
    summary.files.push("02-search.md".to_string());
    Ok(())
}

fn inspect_oai(ctx: &Ctx, client: &mut InspectClient, summary: &mut RunSummary) -> Result<()> {
    let mut report = crate::report_header(ctx, "04 — OAI-PMH");
    let queries = [
        ("Identify", "verb=Identify"),
        ("ListMetadataFormats", "verb=ListMetadataFormats"),
        ("ListSets", "verb=ListSets"),
        ("ListRecords", "verb=ListRecords&metadataPrefix=oai_dc"),
    ];
    for (label, query) in queries {
        let url = format!("{}/cgi/oai2?{query}", ctx.base);
        match get_ok(client, &url) {
            Ok(response) => {
                report.push_str(&format!("\n## {label}\n\n- Status: {}\n", response.status));
                if let Some(code) = first_capture(&response.body, r#"<error code="([^"]+)""#) {
                    let message =
                        first_capture(&response.body, r"<error[^>]*>([^<]+)").unwrap_or_default();
                    report.push_str(&format!("- OAI error: `{code}` — {message}\n"));
                    continue;
                }
                for (field, pattern) in [
                    ("repositoryName", r"<repositoryName>([^<]+)"),
                    ("protocolVersion", r"<protocolVersion>([^<]+)"),
                    ("earliestDatestamp", r"<earliestDatestamp>([^<]+)"),
                    ("deletedRecord", r"<deletedRecord>([^<]+)"),
                    ("granularity", r"<granularity>([^<]+)"),
                ] {
                    if let Some(value) = first_capture(&response.body, pattern) {
                        report.push_str(&format!("- {field}: `{value}`\n"));
                    }
                }
                let prefixes = all_captures(&response.body, r"<metadataPrefix>([^<]+)");
                if !prefixes.is_empty() {
                    report.push_str(&format!("- metadataPrefix: {}\n", prefixes.join(", ")));
                }
                let set_specs = all_captures(&response.body, r"<setSpec>([^<]+)");
                let set_names = all_captures(&response.body, r"<setName>([^<]+)");
                if !set_specs.is_empty() {
                    report.push_str(&format!("- jumlah set: {}\n", set_specs.len()));
                    for (spec, name) in set_specs.iter().zip(set_names.iter()).take(10) {
                        report.push_str(&format!("  - `{spec}` — {name}\n"));
                    }
                }
                let records = count_matches(&response.body, "<record>");
                if records > 0 || label == "ListRecords" {
                    report.push_str(&format!("- jumlah `<record>` di halaman ini: {records}\n"));
                }
                if let Some(token) = first_capture(
                    &response.body,
                    r#"<resumptionToken[^>]*completeListSize="([^"]+)""#,
                ) {
                    report.push_str(&format!(
                        "- resumptionToken ada · completeListSize: `{token}`\n"
                    ));
                } else if response.body.contains("<resumptionToken") {
                    report.push_str("- resumptionToken ada (tanpa completeListSize)\n");
                }
            }
            Err(err) => report.push_str(&format!("\n## {label}\n\n- Gagal: {err}\n")),
        }
    }
    write_report(ctx, "04-oai.md", &report)?;
    summary.files.push("04-oai.md".to_string());
    Ok(())
}

fn inspect_item_and_exports(
    ctx: &Ctx,
    client: &mut InspectClient,
    summary: &mut RunSummary,
    home_html: &str,
) -> Result<()> {
    let home_doc = Html::parse_document(home_html);
    let item_re = re(r"/id/eprint/\d+")?;
    let item_url = links(&home_doc, "a[href*='/id/eprint/']", 20)?
        .iter()
        .find(|l| item_re.is_match(&l.href))
        .map(|l| absolutize(&ctx.base, &l.href));
    let Some(item_url) = item_url else {
        summary
            .highlights
            .push("tautan item tidak ditemukan di beranda".to_string());
        return Ok(());
    };

    let item = get_ok(client, &item_url)?;
    let doc = Html::parse_document(&item.body);
    let mut report = crate::report_header(ctx, "06 — Halaman item, berkas, dan label akses");
    report.push_str(&format!(
        "\n- URL: {}\n- Status: {}\n- Meta DC: {}\n",
        item.url,
        item.status,
        meta_contents(&doc, "DC.title", 3).join(" | ")
    ));

    report.push_str("\n## Judul bagian\n\n");
    for heading in headings(&doc, 20)? {
        report.push_str(&format!("- {heading}\n"));
    }

    // Tautan berkas: /id/eprint/<id>/<docid>/…
    let file_re = re(r"/id/eprint/\d+/\d+")?;
    let doc_links: Vec<crate::extract::LinkInfo> = links(&doc, "a[href]", 500)?
        .into_iter()
        .filter(|l| file_re.is_match(&l.href))
        .take(6)
        .collect();
    report.push_str("\n## Berkas pada halaman item\n\n");
    if doc_links.is_empty() {
        report.push_str("- tidak ada tautan berkas terdeteksi\n");
    }
    for (index, link) in doc_links.iter().enumerate() {
        let full = absolutize(&ctx.base, &link.href);
        let probe_line = match client.probe(&full) {
            Ok(p) => {
                let mut line = format!("status {}", p.status);
                if let Some(location) = &p.location {
                    line.push_str(&format!(" → Location: `{location}`"));
                }
                if p.status == 404 {
                    // EPrints kadang menolak HEAD atau nama berkas; coba GET
                    // tanpa pengalihan dan path dokumen tanpa nama berkas.
                    if let Ok(get_probe) = client.probe_get(&full) {
                        line.push_str(&format!("; GET tanpa pengalihan: {}", get_probe.status));
                    }
                    let doc_dir = full
                        .rsplit_once('/')
                        .map(|(head, _)| head)
                        .unwrap_or(full.as_str());
                    if let Ok(dir_probe) = client.probe(doc_dir) {
                        line.push_str(&format!("; path dokumen: {}", dir_probe.status));
                    }
                }
                line
            }
            Err(err) => format!("gagal: {err}"),
        };
        report.push_str(&format!(
            "{}. Teks tautan: \"{}\"\n   - `{}`\n   - probe HEAD (tanpa ikut pengalihan): {probe_line}\n",
            index + 1,
            link.text,
            link.href
        ));
    }

    // Ekspor: tautan yang mengandung "export" + feed dari beranda.
    let export_links: Vec<crate::extract::LinkInfo> = links(&doc, "a[href*='export']", 40)?
        .into_iter()
        .take(8)
        .collect();
    let mut export_report = crate::report_header(
        ctx,
        "05 — Ekspor data (JSON, BibTeX, EP3, EndNote, Atom, RSS)",
    );
    export_report.push_str(&format!("\nTautan ekspor pada {}:\n\n", item.url));
    if export_links.is_empty() {
        export_report.push_str("- tidak ditemukan tautan `export` pada halaman item\n");
    }
    for link in &export_links {
        let full = absolutize(&ctx.base, &link.href);
        export_report.push_str(&format!("\n### `{}`\n\n", link.href));
        match get_ok(client, &full) {
            Ok(response) => {
                export_report.push_str(&format!(
                    "- Status: {} · Tipe: {}\n",
                    response.status,
                    response.content_type.as_deref().unwrap_or("-")
                ));
                if response.is_json() {
                    match serde_json::from_str::<serde_json::Value>(&response.body) {
                        Ok(value) => export_report.push_str(&format!(
                            "- Bentuk JSON:\n```\n{}\n```\n",
                            json_shape(&value, 2, 15)
                        )),
                        Err(_) => export_report.push_str("- bukan JSON valid\n"),
                    }
                } else {
                    let preview: String = response
                        .body
                        .lines()
                        .filter(|line| !line.trim().is_empty())
                        .take(8)
                        .map(|line| format!("  {}", crate::extract::clip(line, 160)))
                        .collect::<Vec<_>>()
                        .join("\n");
                    export_report.push_str(&format!("- Cuplikan awal:\n```\n{preview}\n```\n"));
                }
            }
            Err(err) => export_report.push_str(&format!("- Gagal: {err}\n")),
        }
    }

    // Feed RSS/Atom dari beranda (rel=alternate).
    let home_doc2 = Html::parse_document(home_html);
    for alt in links(&home_doc2, "link[rel~='alternate']", 10)? {
        let href_lower = alt.href.to_lowercase();
        if !(href_lower.contains("rss")
            || href_lower.contains("atom")
            || href_lower.contains("xml"))
        {
            continue;
        }
        let full = absolutize(&ctx.base, &alt.href);
        export_report.push_str(&format!("\n### Feed `{}`\n\n", alt.href));
        match get_ok(client, &full) {
            Ok(response) => {
                export_report.push_str(&format!(
                    "- Status: {} · Tipe: {}\n- Cuplikan:\n```\n{}\n```\n",
                    response.status,
                    response.content_type.as_deref().unwrap_or("-"),
                    response
                        .body
                        .lines()
                        .filter(|line| !line.trim().is_empty())
                        .take(6)
                        .map(|line| format!("  {}", crate::extract::clip(line, 160)))
                        .collect::<Vec<_>>()
                        .join("\n")
                ));
            }
            Err(err) => export_report.push_str(&format!("- Gagal: {err}\n")),
        }
    }

    // Cadangan: pola baku EPrints `/cgi/export/<id>/<format>/...` bila halaman
    // item tidak menampilkan tautan ekspor.
    if export_links.is_empty() {
        let id_re = re(r"/id/eprint/(\d+)")?;
        let eprint_id = id_re
            .captures(&item.url)
            .and_then(|caps| caps.get(1))
            .map(|m| m.as_str().to_string());
        if let Some(id) = eprint_id {
            export_report.push_str(&format!(
                "\n## Cadangan pola baku EPrints untuk item {id}\n"
            ));
            for format in ["json", "bibtex", "xml", "endnote"] {
                let url = format!("{}/cgi/export/{id}/{format}/{id}.{format}", ctx.base);
                export_report.push_str(&format!("\n### `{url}`\n\n"));
                match get_ok(client, &url) {
                    Ok(response) => {
                        export_report.push_str(&format!(
                            "- Status: {} · Tipe: {}\n",
                            response.status,
                            response.content_type.as_deref().unwrap_or("-")
                        ));
                        if response.ok_status() && response.is_json() {
                            if let Ok(value) =
                                serde_json::from_str::<serde_json::Value>(&response.body)
                            {
                                export_report.push_str(&format!(
                                    "- Bentuk JSON:\n```\n{}\n```\n",
                                    json_shape(&value, 2, 15)
                                ));
                            }
                        } else if response.ok_status() {
                            let preview: String = response
                                .body
                                .lines()
                                .filter(|line| !line.trim().is_empty())
                                .take(8)
                                .map(|line| format!("  {}", clip(line, 160)))
                                .collect::<Vec<_>>()
                                .join("\n");
                            export_report
                                .push_str(&format!("- Cuplikan awal:\n```\n{preview}\n```\n"));
                        }
                    }
                    Err(err) => export_report.push_str(&format!("- Gagal: {err}\n")),
                }
            }
        }
    }

    write_report(ctx, "05-exports.md", &export_report)?;
    summary.files.push("05-exports.md".to_string());
    write_report(ctx, "06-item.md", &report)?;
    summary.files.push("06-item.md".to_string());
    Ok(())
}

fn inspect_login_page(
    ctx: &Ctx,
    client: &mut InspectClient,
    summary: &mut RunSummary,
    home_html: &str,
) -> Result<()> {
    let home_doc = Html::parse_document(home_html);
    let login_url = links(&home_doc, "a[href*='/cgi/users']", 10)?
        .iter()
        .find(|l| l.href.contains("login") || l.href.contains("home"))
        .map(|l| absolutize(&ctx.base, &l.href))
        .unwrap_or_else(|| format!("{}/cgi/users/login", ctx.base));

    let page = get_ok(client, &login_url)?;
    let doc = Html::parse_document(&page.body);
    let mut report = crate::report_header(
        ctx,
        "07 — Formulir login (tampilan anonim, tanpa kredensial)",
    );
    report.push_str(&format!(
        "\n- URL permintaan: `{login_url}`\n- URL akhir (setelah pengalihan): `{}`\n- Status: {}\n",
        page.url, page.status
    ));
    report.push_str("\n## Formulir\n\n");
    let mut found = false;
    for form in forms(&doc)? {
        found = true;
        report.push_str(&format!(
            "- action=`{}` method={}\n",
            form.action, form.method
        ));
        for field in &form.fields {
            report.push_str(&format!(
                "  - `<{} name=\"{}\" type=\"{}\">`{}\n",
                field.tag,
                field.name,
                field.kind,
                field
                    .value
                    .as_ref()
                    .map(|v| format!(" value=`{v}`"))
                    .unwrap_or_default()
            ));
        }
    }
    if !found {
        report.push_str("- tidak ada elemen `<form>` terdeteksi\n");
    }
    report.push_str("\n## Judul bagian\n\n");
    for heading in headings(&doc, 10)? {
        report.push_str(&format!("- {heading}\n"));
    }

    write_report(ctx, "07-login-public.md", &report)?;
    summary.files.push("07-login-public.md".to_string());
    Ok(())
}

fn first_capture(text: &str, pattern: &str) -> Option<String> {
    let re = Regex::new(pattern).ok()?;
    re.captures(text)
        .and_then(|caps| caps.get(1))
        .map(|m| crate::extract::clip(m.as_str(), 200))
}

fn all_captures(text: &str, pattern: &str) -> Vec<String> {
    let Ok(re) = Regex::new(pattern) else {
        return Vec::new();
    };
    re.captures_iter(text)
        .filter_map(|caps| caps.get(1).map(|m| m.as_str().to_string()))
        .collect()
}

fn count_matches(text: &str, needle: &str) -> usize {
    text.matches(needle).count()
}
