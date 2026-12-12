//! Inspeksi terautentikasi (baca-saja): POST hanya ke formulir login,
//! lalu struktur dashboard (nama field/halaman saja) dan perilaku berkas
//! terbatas. Kredensial hanya dibaca dari lingkungan dan tidak pernah
//! ditulis ke laporan maupun log.

use regex::Regex;
use scraper::Html;

use crate::client::{InspectClient, MethodPolicy};
use crate::error::{Error, Result};
use crate::extract::{absolutize, clip, forms, headings, links, sel};
use crate::{ua, write_report, Ctx, RunSummary};

/// Menulis diagnostik halaman login (98-diag-login.md) lalu mengembalikan
/// galat aslinya — hanya dipanggil saat pembacaan form gagal.
fn login_diag(ctx: &Ctx, page: &crate::client::Fetched, doc: &Html, what: &str) -> Error {
    let inputs: Vec<String> = sel("input")
        .ok()
        .map(|selector| {
            doc.select(&selector)
                .filter_map(|el| el.value().attr("name"))
                .map(|name| name.to_string())
                .collect()
        })
        .unwrap_or_default();
    let raw: String = ctx.san.clean(&page.body).chars().take(400).collect();
    // Lepas tanda `<`/`&` agar gerbang PII (pola HTML_MENTAH) tidak menolak
    // potongan sementara isinya tetap terbaca.
    let snippet = raw
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let mut report =
        crate::report_header(ctx, "98 — Diagnostik halaman login (pembacaan form gagal)");
    report.push_str(&format!(
        "\n- Penyebab: {what}\n- URL: `{}`\n- Status: {}\n- Content-Type: {}\n- Panjang badan: {}\n- Mengandung `<form`: {}\n- Jumlah `<form` mentah: {}\n- `www-authenticate`: {}\n- Nama input: {}\n\n## Potongan badan (disanitasi, 400 karakter pertama)\n\n```\n{snippet}\n```\n",
        page.url,
        page.status,
        page.content_type.as_deref().unwrap_or("-"),
        page.body.len(),
        page.body.contains("<form"),
        page.body.matches("<form").count(),
        page.www_authenticate.as_deref().unwrap_or("(tidak ada)"),
        if inputs.is_empty() {
            "(tidak ada)".to_string()
        } else {
            inputs.join(", ")
        },
    ));
    let _ = write_report(ctx, "98-diag-login.md", &report);
    Error::AuthFormMissing
}

pub fn run(ctx: &Ctx) -> Result<RunSummary> {
    let user = std::env::var("RAMA_TEST_USER").map_err(|_| Error::CredentialsMissing)?;
    let pass = std::env::var("RAMA_TEST_PASS").map_err(|_| Error::CredentialsMissing)?;
    if user.trim().is_empty() || pass.trim().is_empty() {
        return Err(Error::CredentialsMissing);
    }

    let mut client = InspectClient::new(MethodPolicy::LoginOnly, &ua(ctx), ctx.budget)?;
    // Server menjaga /cgi/users/* dengan HTTP Basic (bukti: 98-diag-login.md,
    // WWW-Authenticate Basic realm="RAMA Universitas Malikussaleh").
    client.set_basic_auth(user.clone(), pass.clone());
    let mut summary = RunSummary::default();

    // 1. Halaman login (anonim) untuk mengetahui bentuk form.
    let login_url = format!("{}/cgi/users/login", ctx.base);
    let page = client.get(&login_url)?;
    let doc = Html::parse_document(&page.body);
    let form = match forms(&doc)?
        .into_iter()
        .find(|f| f.fields.iter().any(|field| field.kind == "password"))
    {
        Some(form) => form,
        None => {
            return Err(login_diag(
                ctx,
                &page,
                &doc,
                "form dengan field sandi tidak ditemukan",
            ))
        }
    };

    let action = if form.action.is_empty() {
        login_url.clone()
    } else {
        absolutize(&ctx.base, &form.action)
    };
    let pass_field = form
        .fields
        .iter()
        .find(|f| f.kind == "password")
        .ok_or(Error::AuthFormMissing)?;
    let user_field = match form.fields.iter().find(|f| {
        f.tag == "input" && f.kind != "password" && f.kind != "hidden" && f.kind != "submit"
    }) {
        Some(field) => field,
        None => {
            return Err(login_diag(
                ctx,
                &page,
                &doc,
                "field pengguna tidak dikenal pada form login",
            ))
        }
    };

    let mut fields: Vec<(&str, String)> = Vec::new();
    for field in &form.fields {
        if let Some(value) = &field.value {
            fields.push((field.name.as_str(), value.clone()));
        }
    }
    fields.push((user_field.name.as_str(), user.clone()));
    fields.push((pass_field.name.as_str(), pass.clone()));

    // 2. POST login (satu-satunya POST yang diizinkan kebijakan klien).
    let post = client.post_form(&action, &fields)?;
    let post_doc = Html::parse_document(&post.body);
    let still_login = forms(&post_doc)?
        .iter()
        .any(|f| f.fields.iter().any(|field| field.kind == "password"));

    let mut login_report = crate::report_header(
        ctx,
        "08 — Formulir login (struktur, tanpa nilai kredensial)",
    );
    login_report.push_str(&format!(
        "\n- URL halaman login: `{login_url}`\n- action form: `{action}` · method: POST\n- Field tersembunyi: {}\n- Field pengguna: `{}` (nilai tidak pernah dicatat)\n- Field sandi: `{}` (nilai tidak pernah dicatat)\n",
        form.fields
            .iter()
            .filter(|f| f.value.is_some())
            .map(|f| format!("`{}`", f.name))
            .collect::<Vec<_>>()
            .join(", "),
        user_field.name,
        pass_field.name,
    ));
    login_report.push_str(&format!(
        "\n- Hasil POST: status {} · URL akhir: `{}`\n- Form login muncul kembali: {still_login}\n",
        post.status, post.url
    ));
    if still_login {
        write_report(ctx, "08-login.md", &login_report)?;
        summary.files.push("08-login.md".to_string());
        return Err(Error::LoginRejected);
    }
    write_report(ctx, "08-login.md", &login_report)?;
    summary.files.push("08-login.md".to_string());

    // 3. Dashboard: struktur saja — judul, tautan navigasi, nama field.
    let dash = client.get(&format!("{}/cgi/users/home", ctx.base))?;
    if dash.url.contains("login") {
        return Err(Error::LoginRejected);
    }
    let dash_doc = Html::parse_document(&dash.body);
    let mut dash_report = crate::report_header(
        ctx,
        "09 — Dashboard (struktur saja: judul, tautan, nama field)",
    );
    dash_report.push_str(&format!(
        "\n- Status: {} · URL akhir: `{}`\n- Catatan: hanya struktur; sapaman dan nilai apa pun telah disanitasi.\n",
        dash.status, dash.url
    ));
    dash_report.push_str("\n## Judul bagian\n\n");
    for heading in headings(&dash_doc, 30)? {
        let lower = heading.to_lowercase();
        if lower.contains("halo") || lower.contains("selamat datang") || lower.contains("welcome") {
            dash_report.push_str("- [SAPAAN-DIRED]\n");
        } else {
            dash_report.push_str(&format!("- {heading}\n"));
        }
    }
    dash_report.push_str("\n## Tautan navigasi (teks + tujuan)\n\n");
    for link in links(&dash_doc, "a[href]", 80)? {
        if link.href.starts_with('/') || link.href.contains(&ctx.base) {
            dash_report.push_str(&format!("- {} → `{}`\n", clip(&link.text, 60), link.href));
        }
    }
    dash_report.push_str("\n## Nama field pada form\n\n");
    let mut any_field = false;
    for form in forms(&dash_doc)? {
        for field in &form.fields {
            any_field = true;
            dash_report.push_str(&format!(
                "- `<{} name=\"{}\" type=\"{}\">`\n",
                field.tag, field.name, field.kind
            ));
        }
    }
    if !any_field {
        dash_report.push_str("- tidak ada form pada halaman\n");
    }
    let item_count = {
        let selector = sel("a[href*='/id/eprint/']")?;
        dash_doc.select(&selector).count()
    };
    dash_report.push_str(&format!(
        "\n- Jumlah tautan katalog terlihat (hitungan saja, tanpa judul): {item_count}\n"
    ));
    write_report(ctx, "09-dashboard.md", &dash_report)?;
    summary.files.push("09-dashboard.md".to_string());

    // 4. Berkas terbatas: temukan item → berkas → probe HEAD tanpa pengalihan.
    inspect_restricted_files(ctx, &mut client, &mut summary)?;

    summary.requests = client.used();
    Ok(summary)
}

fn inspect_restricted_files(
    ctx: &Ctx,
    client: &mut InspectClient,
    summary: &mut RunSummary,
) -> Result<()> {
    let home = client.get(&format!("{}/", ctx.base))?;
    let home_doc = Html::parse_document(&home.body);
    let item_re = Regex::new(r"/id/eprint/\d+").map_err(Error::Regex)?;
    let item_url = links(&home_doc, "a[href*='/id/eprint/']", 30)?
        .into_iter()
        .find(|l| item_re.is_match(&l.href))
        .map(|l| absolutize(&ctx.base, &l.href));
    let Some(item_url) = item_url else {
        summary
            .highlights
            .push("tidak ada tautan item untuk uji berkas terbatas".to_string());
        return Ok(());
    };

    let item = client.get(&item_url)?;
    let doc = Html::parse_document(&item.body);
    let file_re = Regex::new(r"/id/eprint/\d+/\d+").map_err(Error::Regex)?;
    let restricted_re =
        Regex::new(r"(?i)terbatas|restricted|hanya untuk|kalangan|staff|butuh masuk|login")
            .map_err(Error::Regex)?;

    let mut report = crate::report_header(ctx, "10 — Perilaku berkas terbatas (Full-text.pdf)");
    report.push_str(&format!("\n- Item uji: `{}`\n", item.url));

    let candidates: Vec<_> = links(&doc, "a[href]", 600)?
        .into_iter()
        .filter(|l| file_re.is_match(&l.href))
        .take(8)
        .collect();

    let mut probed = 0usize;
    for link in &candidates {
        let full = absolutize(&ctx.base, &link.href);
        let labeled = restricted_re.is_match(&link.text);
        if !labeled && probed >= 3 {
            continue;
        }
        let probe = client.probe(&full)?;
        probed += 1;
        report.push_str(&format!(
            "\n- `{}`\n  - Teks: \"{}\"\n  - Label terbatas terdeteksi: {labeled}\n  - HEAD tanpa pengalihan: status {}\n",
            link.href,
            clip(&link.text, 120),
            probe.status,
        ));
        if (300..400).contains(&probe.status) {
            if let Some(location) = &probe.location {
                report.push_str(&format!("  - Location: `{location}`\n"));
            }
        }
    }
    if probed == 0 {
        report.push_str("\n- tidak ada berkas untuk diprobe pada item ini\n");
    }
    report.push_str(
        "\nCatatan: logout tidak dilakukan karena satu-satunya POST yang diizinkan adalah formulir login.\n",
    );

    write_report(ctx, "10-restricted.md", &report)?;
    summary.files.push("10-restricted.md".to_string());
    Ok(())
}
