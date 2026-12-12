//! Inspeksi terautentikasi (baca-saja): server RAMA menjaga `/cgi/users/*`
//! dengan HTTP Basic (tanpa formulir login HTML — bukti 98-diag-login.md dan
//! 08-login.md), lalu struktur dashboard (nama field/halaman saja) dan
//! perilaku berkas terbatas. Kredensial hanya dibaca dari lingkungan dan
//! tidak pernah ditulis ke laporan maupun log.

use regex::Regex;
use scraper::Html;

use crate::client::{InspectClient, MethodPolicy};
use crate::error::{Error, Result};
use crate::extract::{absolutize, clip, forms, headings, links, sel};
use crate::{ua, write_report, Ctx, RunSummary};

pub fn run(ctx: &Ctx) -> Result<RunSummary> {
    let user = std::env::var("RAMA_TEST_USER").map_err(|_| Error::CredentialsMissing)?;
    let pass = std::env::var("RAMA_TEST_PASS").map_err(|_| Error::CredentialsMissing)?;
    if user.trim().is_empty() || pass.trim().is_empty() {
        return Err(Error::CredentialsMissing);
    }

    // Dua klien: anonim untuk merekam tantangan login, dan ber-Basic untuk
    // permintaan terautentikasi. Kredensial hanya hidup di header permintaan.
    let mut anon = InspectClient::new(MethodPolicy::LoginOnly, &ua(ctx), ctx.budget)?;
    let mut client = InspectClient::new(MethodPolicy::LoginOnly, &ua(ctx), ctx.budget)?;
    client.set_basic_auth(user, pass);
    let mut summary = RunSummary::default();

    // 1. Struktur login: tanpa kredensial server menjawab 401 +
    //    WWW-Authenticate Basic (tanpa formulir HTML); dengan kredensial,
    //    pengalihan menuju dashboard.
    let login_url = format!("{}/cgi/users/login", ctx.base);
    let challenge = anon.get(&login_url)?;
    let authed = client.get(&login_url)?;
    let authenticated =
        (200..300).contains(&authed.status) && !authed.url.contains("/cgi/users/login");

    let mut login_report = crate::report_header(
        ctx,
        "08 — Struktur login (tantangan HTTP Basic; tanpa formulir HTML)",
    );
    login_report.push_str(&format!(
        "\n- URL login: `{login_url}`\n- Tanpa kredensial: status {} · `www-authenticate`: {} · badan {} byte · mengandung `<form`: {}\n- Dengan kredensial: status {} · URL akhir: `{}` · badan {} byte\n- Catatan: server tidak menyajikan formulir login HTML; autentikasi memakai HTTP Basic pada `/cgi/users/*`. Kebijakan klien tetap POST hanya ke `/cgi/users/login` (tidak diperlukan pada alur ini). Nilai kredensial tidak pernah dicatat.\n",
        challenge.status,
        challenge
            .www_authenticate
            .as_deref()
            .unwrap_or("(tidak ada)"),
        challenge.body.len(),
        challenge.body.contains("<form"),
        authed.status,
        authed.url,
        authed.body.len(),
    ));
    write_report(ctx, "08-login.md", &login_report)?;
    summary.files.push("08-login.md".to_string());
    if !authenticated {
        return Err(Error::LoginRejected);
    }

    // 2. Dashboard: struktur saja — judul, tautan navigasi, nama field.
    //    Halaman tujuan sudah di tangan (pengalihan dari /cgi/users/login).
    let dash = authed;
    if dash.url.contains("/cgi/users/login") {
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

    // 3. Berkas terbatas: temukan item → berkas → probe HEAD tanpa pengalihan.
    inspect_restricted_files(ctx, &mut client, &mut summary)?;

    summary.requests = client.used() + anon.used();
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
