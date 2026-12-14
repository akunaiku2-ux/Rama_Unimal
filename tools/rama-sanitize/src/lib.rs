//! Sanitasi laporan dan fixture RAMA. Tidak menyimpan respons mentah.

use regex::Regex;

const LABELS: &[&str] = &[
    "About",
    "Abstract",
    "Actions (login required)",
    "Archive",
    "Buffer",
    "By Authors",
    "By Divisions",
    "By Subjects",
    "By Years",
    "Deletion",
    "Home",
    "Inbox",
    "Item Status",
    "Item Type",
    "Items",
    "Last Modified",
    "Latest Collections",
    "Live Archive",
    "Logout",
    "Manage deposits",
    "Panduan",
    "Profile",
    "Retired",
    "Review",
    "Saved searches",
    "Status Items",
    "This repository has been indexed by",
    "Title",
    "Top Authors",
    "Top Downloaded Items",
    "Under Review",
    "User Workarea",
    "Account View",
];

const FIELDS: &[&str] = &[
    "screen",
    "format",
    "colid",
    "col",
    "dataset",
    "eprintid",
    "search",
    "q",
    "search_offset",
    "_listing_order",
    "_buffer_offset",
    "_buffer_order",
    "_order",
    "_offset",
    "username",
    "password",
    "login",
    "csrf",
    "csrf_token",
    "_csrf",
    "_token",
    "submit",
    "action",
    "method",
    "get",
    "post",
    "input",
    "select",
    "textarea",
    "button",
    "hidden",
    "text",
    "checkbox",
    "radio",
    "email",
    "image",
];

const FILES: &[&str] = &[
    "01-panduan-mendaftar-akun-di-rama-unimal.pdf",
    "02-panduan-unggah-mandiri-di-rama.pdf",
    "abstrak.pdf",
    "cover.pdf",
    "daftar pustaka.pdf",
    "full-text.pdf",
    "fulltext.pdf",
    "full text.pdf",
    "bab i.pdf",
];

pub const DASHBOARD_FIXTURE: &str = r#"<!doctype html><html><body>
<nav><a href="/cgi/users/home?screen=Items">Manage deposits</a>
<a href="/cgi/users/home?screen=User%3A%3AView">Profile</a>
<a href="/cgi/users/home?screen=User%3A%3ASavedSearches">Saved searches</a>
<a href="/cgi/logout">Logout</a></nav>
<section><a href="/cgi/users/home?screen=Items&amp;set_show_inbox=">Inbox</a>
<a href="/cgi/users/home?screen=Items&amp;set_show_buffer=">Under Review</a>
<a href="/cgi/users/home?screen=Items&amp;set_show_archive=">Live Archive</a>
<a href="/cgi/users/home?screen=Items&amp;set_show_deletion=">Deletion</a></section>
<table><tr><th>Title</th><th>Item Type</th><th>Item Status</th></tr>
<tr><td><a href="/cgi/users/home?screen=EPrint%3A%3AView&amp;eprintid=123">Contoh Karya Sintetis</a></td><td>Thesis</td><td>Under Review</td></tr></table>
<form method="get"><input name="screen" type="hidden"><input name="_action_search" type="submit"></form>
</body></html>
"#;

pub struct Sanitizer {
    patterns: Vec<(Regex, &'static str)>,
    extras: Vec<Regex>,
}

impl Sanitizer {
    pub fn new(extras: Vec<String>) -> Result<Self, regex::Error> {
        let patterns = vec![
            (
                Regex::new(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}")?,
                "[SUREL-DIRED]",
            ),
            (Regex::new(r"\b(?:\d{1,3}\.){3}\d{1,3}\b")?, "[IP-DIRED]"),
            (
                Regex::new(r"\b(?:\+62|62|0)8[1-9][0-9]{6,11}\b")?,
                "[TELEPON-DIRED]",
            ),
            (Regex::new(r"\b[0-9]{16}\b")?, "[NIK-DIRED]"),
            (
                Regex::new(
                    r"(?i)\b(?:phpsessid|eprints[_-]?session|csrftoken|sessionid|password|passwd|kata_sandi)\s*[=:]\s*[^ \t\r\n;,&]+",
                )?,
                "[RAHASIA-DIRED]",
            ),
            (
                Regex::new(r"(?i)\bAuthorization\s*:\s*(?:Basic|Bearer)\s+[A-Za-z0-9+/=_-]+")?,
                "[RAHASIA-DIRED]",
            ),
        ];
        let extras = extras
            .into_iter()
            .filter(|value| !value.trim().is_empty())
            .map(|value| {
                if value.chars().count() < 4 {
                    Regex::new(&format!(r"(?i){}", regex::escape(&value)))
                } else {
                    Regex::new(&format!("(?i){}", regex::escape(&value)))
                }
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self { patterns, extras })
    }

    pub fn clean(&self, text: &str) -> String {
        let mut out = text.to_string();
        for (pattern, replacement) in &self.patterns {
            out = pattern.replace_all(&out, *replacement).to_string();
        }
        for extra in &self.extras {
            out = extra.replace_all(&out, "[RAHASIA-DIRED]").to_string();
        }
        out
    }
}

/// Hanya kosakata UI yang ditinjau boleh tampil; teks lainnya menjadi panjang.
pub fn safe_label(input: &str) -> String {
    let text = input.split_whitespace().collect::<Vec<_>>().join(" ");
    if let Some(label) = LABELS
        .iter()
        .find(|label| label.eq_ignore_ascii_case(&text))
    {
        return (*label).to_string();
    }
    format!("<teks:len={}>", text.chars().count())
}

fn identifier(input: &str) -> bool {
    !input.is_empty()
        && input.len() <= 64
        && input.bytes().enumerate().all(|(index, byte)| {
            byte.is_ascii_alphanumeric()
                || byte == b'_'
                || (index > 0 && matches!(byte, b'-' | b'.' | b':'))
        })
}

pub fn safe_field(input: &str) -> String {
    if FIELDS.iter().any(|field| field.eq_ignore_ascii_case(input))
        || (input.to_ascii_lowercase().starts_with("_action_") && identifier(input))
        || (input.to_ascii_lowercase().starts_with("set_show_") && identifier(input))
    {
        input.to_string()
    } else {
        "<field>".to_string()
    }
}

pub fn safe_cookie_name(input: &str) -> Option<String> {
    (identifier(input) && !input.chars().all(|c| c.is_ascii_digit())).then(|| input.to_string())
}

pub fn safe_content_type(input: &str) -> String {
    let mime = input
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    let Some((kind, subtype)) = mime.split_once('/') else {
        return "<tipe>".to_string();
    };
    let valid = |part: &str| {
        !part.is_empty()
            && part.len() <= 80
            && part
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'+' | b'-'))
    };
    if valid(kind) && valid(subtype) {
        mime
    } else {
        "<tipe>".to_string()
    }
}

/// Hanya host dan path; query, fragment, dan userinfo tidak pernah keluar.
pub fn safe_url(input: &str) -> String {
    let no_query = input.split(['?', '#']).next().unwrap_or_default();
    if let Some((scheme, rest)) = no_query.split_once("://") {
        if scheme != "https" && scheme != "http" {
            return "<url>".to_string();
        }
        let (authority, path) = match rest.find('/') {
            Some(index) => (&rest[..index], &rest[index..]),
            None => (rest, "/"),
        };
        let host = authority.rsplit('@').next().unwrap_or_default();
        if host.is_empty()
            || !host
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b':' | b'[' | b']'))
        {
            return "<url>".to_string();
        }
        return format!("{scheme}://{host}{}", safe_path(path));
    }
    if let Some(rest) = no_query.strip_prefix("//") {
        let (authority, path) = match rest.find('/') {
            Some(index) => (&rest[..index], &rest[index..]),
            None => (rest, "/"),
        };
        let host = authority.rsplit('@').next().unwrap_or_default();
        if host.is_empty()
            || !host
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b':' | b'[' | b']'))
        {
            return "<url>".to_string();
        }
        return format!("//{host}{}", safe_path(path));
    }
    safe_path(no_query)
}

pub fn safe_path(input: &str) -> String {
    let path = input.split(['?', '#']).next().unwrap_or_default();
    if !path.starts_with('/') {
        return "<path>".to_string();
    }
    let parts: Vec<&str> = path.split('/').collect();
    let mut out = Vec::new();
    let mut eprint = false;
    let mut ids = 0usize;
    for (index, part) in parts.iter().enumerate() {
        if part.is_empty() {
            if index == 0 || index + 1 == parts.len() {
                out.push(String::new());
            }
            continue;
        }
        if index > 0 && parts[index - 1] == "eprint" && index > 1 && parts[index - 2] == "id" {
            eprint = true;
        }
        if eprint && ids < 2 && part.chars().all(|c| c.is_ascii_digit()) {
            out.push("{id}".to_string());
            ids += 1;
            continue;
        }
        if part.chars().all(|c| c.is_ascii_digit()) && (8..=12).contains(&part.len()) {
            out.push("{id}".to_string());
            continue;
        }
        if index + 1 == parts.len() && part.to_ascii_lowercase().ends_with(".pdf") {
            let decoded = part
                .to_ascii_lowercase()
                .replace("%20", " ")
                .replace("%2d", "-");
            if FILES.contains(&decoded.as_str()) {
                out.push(part.to_string());
            } else {
                out.push("<berkas>".to_string());
            }
            continue;
        }
        if part.contains('@') || part.contains('=') || part.contains('%') {
            out.push("<segmen>".to_string());
            continue;
        }
        if !identifier(part) {
            out.push("<segmen>".to_string());
        } else {
            out.push(part.to_string());
        }
    }
    let joined = out.join("/");
    if joined.is_empty() {
        "/".to_string()
    } else {
        joined
    }
}

/// Keluaran hanya jumlah dan path; nilai yang cocok tidak pernah ditampilkan.
pub fn pii_hits(text: &str, secrets: &[String]) -> Vec<(usize, &'static str)> {
    let mut hits = Vec::new();
    let email = Regex::new(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}");
    let phone = Regex::new(r"\b(?:\+62|62|0)8[1-9][0-9]{6,11}\b");
    let digits = Regex::new(r"\b[0-9]{8,12}\b");
    let nik = Regex::new(r"\b[0-9]{16}\b");
    let ip = Regex::new(r"\b(?:[0-9]{1,3}\.){3}[0-9]{1,3}\b");
    let cookie = Regex::new(r"(?i)\b(?:phpsessid|eprints[_-]?session|csrftoken|sessionid)\s*[=:]");
    let password = Regex::new(r"(?i)\b(?:password|passwd|kata_sandi)\s*[=:]");
    let evidence = Regex::new(
        r"(?i)(?:\brun\s+(?:(?:CI|autentikasi|publik|public|auth)\s+)?(?:\*\*|`)?|actions/runs/|Content-Length:\s*)[0-9]{8,12}\b",
    );
    for (index, line) in text.lines().enumerate() {
        let cleaned = evidence
            .as_ref()
            .map(|r| r.replace_all(line, "<bukti>").into_owned())
            .unwrap_or_else(|_| line.to_string());
        let checks = [
            ("SUREL", email.as_ref().is_ok_and(|r| r.is_match(&cleaned))),
            (
                "TELEPON",
                phone.as_ref().is_ok_and(|r| r.is_match(&cleaned)),
            ),
            (
                "ANGKA_IDENTITAS",
                digits.as_ref().is_ok_and(|r| r.is_match(&cleaned)),
            ),
            ("NIK", nik.as_ref().is_ok_and(|r| r.is_match(&cleaned))),
            ("IPV4", ip.as_ref().is_ok_and(|r| r.is_match(&cleaned))),
            ("SESI", cookie.as_ref().is_ok_and(|r| r.is_match(&cleaned))),
            (
                "SANDI",
                password.as_ref().is_ok_and(|r| r.is_match(&cleaned)),
            ),
            (
                "HTML_MENTAH",
                cleaned.to_ascii_lowercase().contains("<!doctype html")
                    || cleaned.to_ascii_lowercase().contains("<html"),
            ),
            (
                "RAHASIA",
                secrets.iter().any(|s| {
                    !s.is_empty()
                        && cleaned
                            .to_ascii_lowercase()
                            .contains(&s.to_ascii_lowercase())
                }),
            ),
        ];
        for (name, hit) in checks {
            if hit {
                hits.push((index + 1, name));
            }
        }
    }
    hits
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]
    use super::*;

    #[test]
    fn label_dan_path_tidak_menyalin_pii() {
        assert_eq!(safe_label("  Manage  deposits "), "Manage deposits");
        assert_eq!(safe_label("Nama Pribadi"), "<teks:len=12>");
        assert_eq!(
            safe_url("https://user@rama.test/id/eprint/12345/8/Full-text.pdf?token=private#x"),
            "https://rama.test/id/eprint/{id}/{id}/Full-text.pdf"
        );
        assert_eq!(
            safe_path("/id/eprint/12345/8/rahasia.pdf"),
            "/id/eprint/{id}/{id}/<berkas>"
        );
    }

    #[test]
    fn field_dan_header_aman() {
        assert_eq!(safe_field("_action_search"), "_action_search");
        assert_eq!(safe_field("user@example.test"), "<field>");
        assert_eq!(safe_field("NamaPribadi"), "<field>");
        assert_eq!(
            safe_path("/id/eprint/42/7/Full%20text.pdf"),
            "/id/eprint/{id}/{id}/Full%20text.pdf"
        );
        assert_eq!(
            safe_content_type("Application/PDF; token=private"),
            "application/pdf"
        );
        assert_eq!(
            safe_cookie_name("session_id").as_deref(),
            Some("session_id")
        );
        assert_eq!(safe_cookie_name("user@example.test"), None);
        assert_eq!(safe_cookie_name("12345678"), None);
    }

    #[test]
    fn gate_tidak_mencetak_nilai_dan_mengecualikan_bukti_ci() {
        assert!(pii_hits("run 49230624603", &[]).is_empty());
        assert!(pii_hits("run **49230624603**", &[]).is_empty());
        assert!(pii_hits("run CI **49230624603**", &[]).is_empty());
        assert!(pii_hits("run autentikasi **49230624603**", &[]).is_empty());
        assert!(pii_hits("Content-Length: 12345678", &[]).is_empty());
        assert!(pii_hits("https://github.com/a/b/actions/runs/49230624603", &[]).is_empty());
        assert_eq!(pii_hits("id 12345678", &[]), vec![(1, "ANGKA_IDENTITAS")]);
        assert_eq!(pii_hits("sessionid=private", &[]), vec![(1, "SESI")]);
        assert_eq!(pii_hits("password=private", &[]), vec![(1, "SANDI")]);
        assert_eq!(pii_hits("contoh@example.test", &[]), vec![(1, "SUREL")]);
    }

    #[test]
    fn sanitizer_meredaksi_nilai_rahasia() {
        let san = Sanitizer::new(vec!["rahasia-uji".to_string()]).unwrap();
        assert_eq!(san.clean("password=private"), "[RAHASIA-DIRED]");
        assert_eq!(san.clean("Authorization: Basic abc123"), "[RAHASIA-DIRED]");
        assert_eq!(san.clean("rahasia-uji"), "[RAHASIA-DIRED]");
    }

    #[test]
    fn fixture_sintetis_lolos_gate() {
        assert!(pii_hits(DASHBOARD_FIXTURE, &[])
            .iter()
            .all(|(_, name)| *name == "HTML_MENTAH"));
        assert!(DASHBOARD_FIXTURE.contains("Contoh Karya Sintetis"));
    }
}
