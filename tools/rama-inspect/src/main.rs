//! rama-inspect — inspeksi baca-saja RAMA untuk fase F1.
//!
//! Kebijakan:
//! - Metode: GET/HEAD saja; POST hanya ke `/cgi/users/login` (mode auth).
//! - Jarak minimum 1,1 detik antar-permintaan; backoff 429/503.
//! - Anggaran permintaan sebagai jaring pengaman anti-crawling.
//! - Semua laporan disanitasi sebelum ditulis; gerbang PII terpisah
//!   (`scripts/leak-scan/pii_scan.py`) memeriksa ulang di CI.

mod auth;
mod browse;
mod client;
mod error;
mod extract;
mod public;

use std::path::PathBuf;

use rama_sanitize::{safe_url, Sanitizer};

use crate::error::{Error, Result};

pub struct Ctx {
    pub base: String,
    pub out: PathBuf,
    pub repo: String,
    pub version: String,
    pub stamp: String,
    pub run_id: String,
    pub budget: usize,
    pub san: Sanitizer,
}

#[derive(Default)]
pub struct RunSummary {
    pub requests: usize,
    pub files: Vec<String>,
    pub highlights: Vec<String>,
}

pub fn ua(ctx: &Ctx) -> String {
    format!(
        "RamaUnimalMobile/{} (+{}; klien tidak resmi)",
        ctx.version, ctx.repo
    )
}

pub fn report_header(ctx: &Ctx, title: &str) -> String {
    format!(
        "# {title}\n\n- Label bukti: [HASIL-INSPEKSI]\n- Alat: rama-inspect {}\n- Waktu: {} (run {})\n- Basis: {}\n- User-Agent: {}\n",
        ctx.version,
        ctx.stamp,
        ctx.run_id,
        safe_url(&ctx.base),
        ua(ctx)
    )
}

pub fn write_report(ctx: &Ctx, name: &str, body: &str) -> Result<()> {
    std::fs::create_dir_all(&ctx.out)?;
    let clean = ctx.san.clean(body);
    std::fs::write(ctx.out.join(name), clean)?;
    Ok(())
}

fn usage() -> String {
    "pemakaian: rama-inspect (public|auth|browse) --out <dir> [--base-url <url>] \
[--repo-url <url>] [--app-version <v>] [--stamp <iso>] [--run-id <id>] [--budget <n>]"
        .to_string()
}

fn parse_args(args: &[String]) -> Result<(String, Ctx)> {
    let mut mode = String::new();
    let mut out = PathBuf::new();
    let mut base = String::from("https://rama.unimal.ac.id");
    let mut repo = String::from("https://github.com/akunaiku2-ux/Rama_Unimal");
    let mut version = String::from("0.1.0");
    let mut stamp = String::from("tanpa-stempel");
    let mut run_id = String::from("lokal");
    let mut budget = 60usize;

    let mut index = 0usize;
    while index < args.len() {
        let arg = args[index].as_str();
        match arg {
            "public" | "auth" | "browse" if mode.is_empty() => mode = arg.to_string(),
            "--out" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| Error::Usage("--out kekurangan nilai".into()))?;
                out = PathBuf::from(value);
            }
            "--base-url" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| Error::Usage("--base-url kekurangan nilai".into()))?;
                base = value.clone();
            }
            "--repo-url" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| Error::Usage("--repo-url kekurangan nilai".into()))?;
                repo = value.clone();
            }
            "--app-version" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| Error::Usage("--app-version kekurangan nilai".into()))?;
                version = value.clone();
            }
            "--stamp" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| Error::Usage("--stamp kekurangan nilai".into()))?;
                stamp = value.clone();
            }
            "--run-id" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| Error::Usage("--run-id kekurangan nilai".into()))?;
                run_id = value.clone();
            }
            "--budget" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| Error::Usage("--budget kekurangan nilai".into()))?;
                budget = value
                    .parse::<usize>()
                    .map_err(|_| Error::Usage("--budget harus angka".into()))?;
            }
            other => return Err(Error::Usage(format!("argumen tak dikenal: {other}"))),
        }
        index += 1;
    }

    if mode.is_empty() {
        return Err(Error::Usage(usage()));
    }
    if out.as_os_str().is_empty() {
        return Err(Error::Usage("--out wajib diisi".into()));
    }
    while base.ends_with('/') {
        base.pop();
    }

    let extras = if mode == "auth" {
        ["RAMA_TEST_USER", "RAMA_TEST_PASS"]
            .iter()
            .filter_map(|key| std::env::var(key).ok())
            .collect()
    } else {
        Vec::new()
    };
    let san = Sanitizer::new(extras)?;

    Ok((
        mode,
        Ctx {
            base,
            out,
            repo,
            version,
            stamp,
            run_id,
            budget,
            san,
        },
    ))
}

fn write_summary(ctx: &Ctx, summary: &RunSummary, mode: &str) -> Result<()> {
    let mut body = report_header(ctx, "Ringkasan inspeksi");
    body.push_str(&format!(
        "\n- Mode: `{mode}`\n- Permintaan dipakai: {} / {}\n",
        summary.requests, ctx.budget
    ));
    body.push_str("\n## Berkas laporan\n\n");
    for file in &summary.files {
        body.push_str(&format!("- `{file}`\n"));
    }
    if !summary.highlights.is_empty() {
        body.push_str("\n## Catatan\n\n");
        for highlight in &summary.highlights {
            body.push_str(&format!("- {highlight}\n"));
        }
    }
    body.push_str(
        "\nSemua isi telah melewati sanitisasi; verifikasi akhir oleh gerbang PII di CI.\n",
    );
    let name = if mode == "auth" {
        "_ringkasan-auth.md"
    } else {
        "_ringkasan.md"
    };
    write_report(ctx, name, &body)?;
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mode, ctx) = match parse_args(&args) {
        Ok(parsed) => parsed,
        Err(err) => {
            eprintln!("galat penggunaan: {err}");
            std::process::exit(2);
        }
    };

    let result = match mode.as_str() {
        "auth" => auth::run(&ctx),
        "browse" => browse::run(&ctx),
        _ => public::run(&ctx),
    };

    match result {
        Ok(summary) => {
            if let Err(err) = write_summary(&ctx, &summary, &mode) {
                eprintln!(
                    "gagal menulis ringkasan: {}",
                    ctx.san.clean(&err.to_string())
                );
                std::process::exit(1);
            }
            println!(
                "selesai: mode={mode} permintaan={} berkas={}",
                summary.requests,
                summary.files.len() + 1
            );
            for file in &summary.files {
                println!("  - {file}");
            }
        }
        Err(err) => {
            let message = ctx.san.clean(&err.to_string());
            eprintln!("inspeksi gagal: {message}");
            let _ = write_report(
                &ctx,
                "99-galat.md",
                &format!("Galat inspeksi mode={mode}: {message}\n"),
            );
            std::process::exit(1);
        }
    }
}
