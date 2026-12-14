use std::fs;
use std::path::{Path, PathBuf};

use rama_sanitize::{pii_hits, DASHBOARD_FIXTURE};

fn files(path: &Path, output: &mut Vec<PathBuf>) -> std::io::Result<()> {
    if path.is_dir() {
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let file = entry.path();
            if entry.file_type()?.is_dir() {
                if entry.file_name() == ".git" {
                    continue;
                }
                files(&file, output)?;
            } else if entry.file_type()?.is_file() {
                output.push(file);
            }
        }
    } else if path.is_file() {
        output.push(path.to_path_buf());
    }
    Ok(())
}

fn secrets() -> Vec<String> {
    ["RAMA_TEST_USER", "RAMA_TEST_PASS"]
        .iter()
        .filter_map(|key| std::env::var(key).ok())
        .filter(|value| !value.is_empty())
        .collect()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let command = args.next().unwrap_or_default();
    match command.as_str() {
        "fixture" => {
            let target = args
                .next()
                .ok_or("pemakaian: rama-sanitize fixture <output>")?;
            let path = Path::new(&target);
            if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
                fs::create_dir_all(parent)?;
            }
            fs::write(path, DASHBOARD_FIXTURE)?;
            println!("fixture sintetis ditulis");
        }
        "fixture-check" => {
            let target = args
                .next()
                .ok_or("pemakaian: rama-sanitize fixture-check <file>")?;
            let text = fs::read_to_string(&target)?;
            if text != DASHBOARD_FIXTURE
                || pii_hits(&text, &secrets())
                    .iter()
                    .any(|(_, name)| *name != "HTML_MENTAH")
            {
                eprintln!("fixture tidak cocok atau mengandung PII");
                std::process::exit(1);
            }
            println!("fixture sintetis: LULUS");
        }
        "pii-gate" => {
            let mut targets = Vec::new();
            for arg in args {
                files(Path::new(&arg), &mut targets)?;
            }
            if targets.is_empty() {
                return Err("tidak ada berkas untuk gerbang PII".into());
            }
            let mut count = 0usize;
            for path in targets {
                let bytes = fs::read(&path)?;
                if bytes.contains(&0) {
                    continue;
                }
                let text = String::from_utf8_lossy(&bytes);
                for (line, pattern) in pii_hits(&text, &secrets()) {
                    println!("{}:{line}: {pattern}", path.display());
                    count += 1;
                }
            }
            if count > 0 {
                eprintln!("PII-GATE: GAGAL ({count} temuan, nilai tidak ditampilkan)");
                std::process::exit(1);
            }
            println!("PII-GATE: LULUS");
        }
        _ => return Err(
            "pemakaian: rama-sanitize (pii-gate <paths...>|fixture <output>|fixture-check <file>)"
                .into(),
        ),
    }
    Ok(())
}
