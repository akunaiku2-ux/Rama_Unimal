//! Inspeksi terautentikasi baca-saja. Tidak menulis respons, cookie, atau nilai pribadi.

use std::collections::HashSet;

use rama_sanitize::{safe_content_type, safe_field, safe_label, safe_url};
use regex::Regex;
use scraper::{ElementRef, Html};

use crate::client::{Fetched, InspectClient, MethodPolicy};
use crate::error::{Error, Result};
use crate::extract::{forms, headings, links, sel};
use crate::{ua, write_report, Ctx, RunSummary};

fn resolve(base: &str, href: &str) -> Option<String> {
    let root = reqwest::Url::parse(base).ok()?;
    let url = root.join(href).ok()?;
    if !url.username().is_empty()
        || url.password().is_some()
        || url.scheme() != root.scheme()
        || url.host_str() != root.host_str()
        || url.port() != root.port()
    {
        return None;
    }
    Some(url.to_string())
}

fn route(url: &str) -> Option<(&'static str, &'static str)> {
    let parsed = reqwest::Url::parse(url).ok()?;
    if parsed.path() != "/cgi/users/home" {
        return None;
    }
    let pairs: Vec<_> = parsed.query_pairs().collect();
    let screen = pairs
        .iter()
        .find(|(key, _)| key == "screen")
        .map(|(_, value)| value.as_ref());
    match screen {
        Some("Items") => {
            if pairs.iter().any(|(key, _)| key == "set_show_inbox") {
                Some(("Inbox", "Items"))
            } else if pairs.iter().any(|(key, _)| key == "set_show_buffer") {
                Some(("Under Review", "Items"))
            } else if pairs.iter().any(|(key, _)| key == "set_show_archive") {
                Some(("Live Archive", "Items"))
            } else if pairs.iter().any(|(key, _)| key == "set_show_deletion") {
                Some(("Deletion", "Items"))
            } else {
                Some(("Manage deposits", "Items"))
            }
        }
        Some("User::View") => Some(("Profile", "User::View")),
        Some("User::SavedSearches") => Some(("Saved searches", "User::SavedSearches")),
        Some("EPrint::View")
            if pairs
                .iter()
                .any(|(key, value)| key == "eprintid" && !value.is_empty()) =>
        {
            Some(("Status Items", "EPrint::View"))
        }
        _ => None,
    }
}

fn read_only_route(base: &str, url: &str) -> Option<String> {
    let (_, screen) = route(url)?;
    let root = reqwest::Url::parse(base).ok()?;
    let mut target = root.join("/cgi/users/home").ok()?;
    target.query_pairs_mut().append_pair("screen", screen);
    if screen == "EPrint::View" {
        let parsed = reqwest::Url::parse(url).ok()?;
        let id = parsed
            .query_pairs()
            .find(|(key, value)| {
                key == "eprintid" && !value.is_empty() && value.chars().all(|c| c.is_ascii_digit())
            })?
            .1
            .into_owned();
        target.query_pairs_mut().append_pair("eprintid", &id);
    }
    Some(target.to_string())
}

fn dashboard_marker(doc: &Html, base: &str) -> bool {
    let Ok(selector) = sel("a[href]") else {
        return false;
    };
    doc.select(&selector)
        .filter_map(|el| el.value().attr("href"))
        .filter_map(|href| resolve(base, href))
        .any(|url| {
            reqwest::Url::parse(&url).is_ok_and(|parsed| parsed.path() == "/cgi/logout")
                || route(&url)
                    .is_some_and(|(_, screen)| screen == "Items" || screen == "User::View")
        })
}

fn report_structure(report: &mut String, doc: &Html, base: &str) -> Result<()> {
    report.push_str("\n## Judul bagian (kosakata UI atau panjang teks)\n\n");
    for heading in headings(doc, 30)? {
        report.push_str(&format!("- {}\n", safe_label(&heading)));
    }
    report.push_str("\n## Tautan internal (query/token dibuang)\n\n");
    for link in links(doc, "a[href]", 120)? {
        let Some(url) = resolve(base, &link.href) else {
            continue;
        };
        let label = safe_label(&link.text);
        if let Some((name, screen)) = route(&url) {
            report.push_str(&format!(
                "- {name} → `{}` (screen={screen})\n",
                safe_url(&url)
            ));
        } else {
            report.push_str(&format!("- {label} → `{}`\n", safe_url(&url)));
        }
    }
    report.push_str("\n## Nama field (tanpa nilai)\n\n");
    let mut count = 0usize;
    for form in forms(doc)? {
        report.push_str(&format!(
            "- form method={} action={}\n",
            safe_field(&form.method),
            safe_url(&form.action)
        ));
        for field in form.fields {
            count += 1;
            let kind = match field.kind.as_str() {
                "hidden" | "text" | "submit" | "image" | "select" | "textarea" | "checkbox"
                | "radio" | "email" | "password" => field.kind.as_str(),
                _ => "<type>",
            };
            report.push_str(&format!(
                "- {} name={} type={}\n",
                safe_field(&field.tag),
                safe_field(&field.name),
                kind
            ));
        }
    }
    if count == 0 {
        report.push_str("- tidak ada field\n");
    }
    let selector = sel("a[href*='/id/eprint/']")?;
    report.push_str(&format!(
        "\n- Jumlah tautan katalog (tanpa judul): {}\n",
        doc.select(&selector).count()
    ));
    Ok(())
}

fn headers(report: &mut String, fetched: &Fetched) {
    report.push_str(&format!(
        "- Status: {}\n- URL akhir: `{}`\n- Tantangan HTTP Basic: {}\n",
        fetched.status,
        safe_url(&fetched.url),
        fetched
            .www_authenticate
            .as_deref()
            .is_some_and(|h| h.to_ascii_lowercase().starts_with("basic"))
    ));
    if let Some(kind) = &fetched.content_type {
        report.push_str(&format!("- Content-Type: {}\n", safe_content_type(kind)));
    }
    if let Some(length) = fetched.content_length {
        report.push_str(&format!("- Content-Length: {length}\n"));
    }
    if let Some(location) = &fetched.location {
        report.push_str(&format!("- Location: `{}`\n", safe_url(location)));
    }
    if !fetched.cookie_names.is_empty() {
        report.push_str(&format!(
            "- Nama cookie (tanpa nilai): {}\n",
            fetched.cookie_names.join(", ")
        ));
    }
}

pub fn run(ctx: &Ctx) -> Result<RunSummary> {
    let user = std::env::var("RAMA_TEST_USER").map_err(|_| Error::CredentialsMissing)?;
    let pass = std::env::var("RAMA_TEST_PASS").map_err(|_| Error::CredentialsMissing)?;
    if user.trim().is_empty() || pass.trim().is_empty() {
        return Err(Error::CredentialsMissing);
    }
    let mut anon = InspectClient::new(MethodPolicy::ReadOnly, &ua(ctx), ctx.budget)?;
    let mut client = anon.new_shared(MethodPolicy::LoginOnly, &ua(ctx))?;
    client.set_basic_auth(user, pass, &ctx.base);
    let mut summary = RunSummary::default();
    let login_url = format!("{}/cgi/users/login", ctx.base);
    let challenge = anon.get_no_redirect(&login_url)?;
    let initial = client.get_no_redirect(&login_url)?;
    let mut login = crate::report_header(ctx, "08 — Struktur login (HTTP Basic, baca-saja)");
    login.push_str("\n## Tanpa kredensial\n\n");
    headers(&mut login, &challenge);
    login.push_str(&format!(
        "- Penanda form HTML: {}\n",
        challenge.body.to_ascii_lowercase().contains("<form")
    ));
    login.push_str("\n## Dengan kredensial\n\n");
    headers(&mut login, &initial);
    let dash = if !(300..400).contains(&initial.status) {
        initial
    } else {
        let location = initial.location.as_deref().ok_or(Error::LoginRejected)?;
        let target = resolve(&ctx.base, location).ok_or(Error::LoginRejected)?;
        client.get(&target)?
    };
    login.push_str("\n## Respons akhir\n\n");
    headers(&mut login, &dash);
    login.push_str("\n- Kredensial tidak dicatat; tidak ada POST pada alur HTTP Basic.\n");
    write_report(ctx, "08-login.md", &login)?;
    summary.files.push("08-login.md".to_string());
    if !(200..300).contains(&dash.status)
        || !dashboard_marker(&Html::parse_document(&dash.body), &ctx.base)
    {
        return Err(Error::LoginRejected);
    }

    let mut report = crate::report_header(ctx, "09 — Dashboard (struktur tersanitasi)");
    report.push_str("\n## Dashboard awal\n\n");
    headers(&mut report, &dash);
    let doc = Html::parse_document(&dash.body);
    report_structure(&mut report, &doc, &ctx.base)?;
    let mut seen = HashSet::new();
    let mut routes = Vec::new();
    for link in links(&doc, "a[href]", 150)? {
        let Some(url) = resolve(&ctx.base, &link.href) else {
            continue;
        };
        let Some((label, screen)) = route(&url) else {
            continue;
        };
        if screen == "Items" && label != "Manage deposits" {
            continue;
        }
        if screen == "EPrint::View" {
            continue;
        }
        let Some(target) = read_only_route(&ctx.base, &url) else {
            continue;
        };
        if seen.insert(screen) {
            routes.push((label, target));
        }
    }
    for (label, url) in routes.into_iter().take(3) {
        let page = client.get(&url)?;
        report.push_str(&format!("\n## {label}\n\n"));
        headers(&mut report, &page);
        report_structure(&mut report, &Html::parse_document(&page.body), &ctx.base)?;
    }
    write_report(ctx, "09-dashboard.md", &report)?;
    summary.files.push("09-dashboard.md".to_string());
    inspect_restricted_files(ctx, &mut anon, &mut client, &mut summary)?;
    summary.requests = client.used() + anon.used();
    Ok(summary)
}

fn item_ids(doc: &Html, base: &str) -> Vec<String> {
    let Ok(selector) = sel(".ep_latest_tool_result a[href*='/id/eprint/']") else {
        return Vec::new();
    };
    let Ok(fallback) = sel("a[href*='/id/eprint/']") else {
        return Vec::new();
    };
    let selected = if doc.select(&selector).next().is_some() {
        selector
    } else {
        fallback
    };
    let mut ids = Vec::new();
    for element in doc.select(&selected) {
        let Some(href) = element.value().attr("href") else {
            continue;
        };
        let Some(url) = resolve(base, href) else {
            continue;
        };
        let Ok(parsed) = reqwest::Url::parse(&url) else {
            continue;
        };
        let mut parts = parsed.path().split('/').filter(|part| !part.is_empty());
        if parts.next() != Some("id") || parts.next() != Some("eprint") {
            continue;
        }
        let Some(id) = parts.next() else {
            continue;
        };
        if !id.chars().all(|c| c.is_ascii_digit())
            || id.parse::<u64>().is_ok_and(|value| value == 1)
            || ids.iter().any(|v| v == id)
        {
            continue;
        }
        ids.push(id.to_string());
    }
    ids
}

fn full_text(doc: &Html, base: &str) -> Vec<(String, bool)> {
    let Ok(selector) = sel("a[href]") else {
        return Vec::new();
    };
    let Ok(file) = Regex::new(r"(?i)/id/eprint/[0-9]+/[0-9]+/[^?#]*full[-_ ]?(?:%20)?text\.pdf")
    else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for element in doc.select(&selector) {
        let Some(href) = element.value().attr("href") else {
            continue;
        };
        let Some(url) = resolve(base, href) else {
            continue;
        };
        if !file.is_match(&url) || out.iter().any(|(old, _)| old == &url) {
            continue;
        }
        let mut labeled = false;
        let mut node = element.parent();
        for _ in 0..4 {
            let Some(parent) = node.take() else {
                break;
            };
            let Some(parent) = ElementRef::wrap(parent) else {
                break;
            };
            let name = parent.value().name();
            let class = parent
                .value()
                .attr("class")
                .unwrap_or_default()
                .to_ascii_lowercase();
            let text = parent.text().collect::<String>().to_ascii_lowercase();
            if (name == "tr"
                || name == "li"
                || class.contains("document")
                || class.contains("file")
                || class.contains("attachment"))
                && text.len() <= 2000
                && (text.contains("restricted")
                    || text.contains("registered users only")
                    || text.contains("khusus anggota")
                    || text.contains("terbatas"))
            {
                labeled = true;
                break;
            }
            node = parent.parent();
        }
        out.push((url, labeled));
    }
    out
}

fn inspect_restricted_files(
    ctx: &Ctx,
    anon: &mut InspectClient,
    client: &mut InspectClient,
    summary: &mut RunSummary,
) -> Result<()> {
    // Pengecualian F1 untuk endpoint baca-saja ini tercatat D-014; tidak ada crawl.
    let latest = format!("{}/cgi/latest_tool?mode=fplatest&mainonly=yes", ctx.base);
    let mut ids = match anon.get(&latest) {
        Ok(page) => item_ids(&Html::parse_document(&page.body), &ctx.base),
        Err(_) => Vec::new(),
    };
    if ids.is_empty() {
        let home = anon.get(&format!("{}/", ctx.base))?;
        ids = item_ids(&Html::parse_document(&home.body), &ctx.base);
    }
    let mut report = crate::report_header(ctx, "10 — Perilaku berkas terbatas (Full-text.pdf)");
    let mut found = false;
    for id in ids.into_iter().take(3) {
        let item = format!("{}/id/eprint/{id}/", ctx.base);
        let page = anon.get(&item)?;
        let candidates = full_text(&Html::parse_document(&page.body), &ctx.base);
        let Some((url, labeled)) = candidates.into_iter().find(|(_, labeled)| *labeled) else {
            continue;
        };
        found = true;
        report.push_str(&format!(
            "\n- Item: `{}`\n- Berkas: `{}`\n- Label terbatas: {labeled}\n",
            safe_url(&item),
            safe_url(&url)
        ));
        let guest = anon.probe_file(&url)?;
        let member = client.probe_file(&url)?;
        for (mode, probe) in [("tanpa sesi", guest), ("dengan sesi", member)] {
            report.push_str(&format!("\n### {mode}\n\n- Status: {}\n- PDF magic bytes: {}\n- Penanda login HTML: {}\n- Tantangan HTTP Basic: {}\n", probe.status, probe.pdf_magic, probe.login_marker, probe.basic_challenge));
            if let Some(kind) = probe.content_type {
                report.push_str(&format!("- Content-Type: {}\n", safe_content_type(&kind)));
            }
            if let Some(length) = probe.content_length {
                report.push_str(&format!("- Content-Length: {length}\n"));
            }
            if let Some(location) = probe.location {
                report.push_str(&format!("- Location: `{}`\n", safe_url(&location)));
            }
            if !probe.cookie_names.is_empty() {
                report.push_str(&format!(
                    "- Nama cookie (tanpa nilai): {}\n",
                    probe.cookie_names.join(", ")
                ));
            }
        }
        break;
    }
    if !found {
        report.push_str("\n- Tidak ditemukan Full-text.pdf berlabel terbatas pada tiga karya publik terbaru yang diperiksa. Tidak mengklaim akses.\n");
    }
    write_report(ctx, "10-restricted.md", &report)?;
    summary.files.push("10-restricted.md".to_string());
    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn rute_hanya_menu_dikenal() {
        assert_eq!(
            route("https://rama.test/cgi/users/home?screen=Items&set_show_buffer="),
            Some(("Under Review", "Items"))
        );
        assert_eq!(
            route("https://rama.test/cgi/users/home?screen=User%3A%3AView"),
            Some(("Profile", "User::View"))
        );
        assert_eq!(
            route("https://rama.test/cgi/users/home?screen=Unknown"),
            None
        );
    }

    #[test]
    fn rute_baca_saja_tidak_meneruskan_parameter_perubahan() {
        let url = "https://rama.test/cgi/users/home?screen=Items&set_show_buffer=&dataset=eprint";
        let target = read_only_route("https://rama.test", url).unwrap();
        assert_eq!(target, "https://rama.test/cgi/users/home?screen=Items");
        assert!(!target.contains("set_show"));
    }

    #[test]
    fn full_text_berlabel_terbatas_dan_tanpa_nama_pribadi() {
        let html = r#"<table><tr><td>Restricted to Registered users only</td><td><a href="/id/eprint/42/7/Full-text.pdf">Download</a></td></tr><tr><td>Public</td><td><a href="/id/eprint/42/8/Cover.pdf">Download</a></td></tr></table>"#;
        let files = full_text(&Html::parse_document(html), "https://rama.test");
        assert_eq!(files.len(), 1);
        assert!(files[0].1);
    }

    #[test]
    fn panduan_tidak_dipilih_sebagai_item_terbaru() {
        let html = r#"<a href="/id/eprint/1/">Panduan</a><div class="ep_latest_tool_result"><a href="/id/eprint/42/">Karya</a></div><a href="/id/eprint/99/">Top Downloads</a>"#;
        assert_eq!(
            item_ids(&Html::parse_document(html), "https://rama.test"),
            vec!["42"]
        );
    }
}
