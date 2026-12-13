//! Struktur dashboard akun — **hanya struktur**: penanda halaman dan
//! tautan navigasi. Tanpa nilai data pribadi (aturan: isi terautentikasi
//! tidak diekstrak ke laporan/UI di fase ini).
//!
//! Dasar [HASIL-INSPEKSI] `docs/rea/rama/09-dashboard.md`: URL
//! `/cgi/users/home` (200 dengan autentikasi), penanda Logout (`/cgi/logout`)
//! — tautan itu hanya ada pada sesi masuk; Profile (`screen=User%3A%3AView`)
//! terlihat pada inspeksi pemilik tetapi tidak diwajibkan (peran akun bisa
//! menyajikan menu berbeda).

use std::collections::HashSet;

use rama_parse::{clip, sel};
use scraper::Html;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error(transparent)]
    Parse(#[from] rama_parse::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

/// Tautan navigasi dashboard (label + href) — mis. Profile, Saved searches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DashboardLink {
    pub label: String,
    pub href: String,
}

/// Penanda struktural dashboard: ada tautan Logout (`/cgi/logout`) —
/// hanya disajikan kepada sesi yang sudah masuk. Profile tidak
/// diwajibkan agar login tetap diterima untuk peran akun berbeda
/// yang menu berbeda pula (temuan pascarilis: "internal" pada akun
/// non-pemilik).
pub fn is_dashboard(doc: &Html) -> Result<bool> {
    let anchor = sel("a")?;
    for element in doc.select(&anchor) {
        let href = element.value().attr("href").unwrap_or_default();
        if href.contains("/cgi/logout") {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Kumpulkan tautan navigasi dashboard (URL `/cgi/users/home` atau
/// `/cgi/logout`, dedupe, dibatasi `limit`).
pub fn parse_dashboard_links(doc: &Html, limit: usize) -> Result<Vec<DashboardLink>> {
    let anchor = sel("a")?;
    let mut out: Vec<DashboardLink> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for element in doc.select(&anchor) {
        let href = element.value().attr("href").unwrap_or_default();
        if !href.contains("/cgi/users/home") && !href.contains("/cgi/logout") {
            continue;
        }
        let label = clip(&element.text().collect::<String>(), 60);
        if label.is_empty() || !seen.insert(href.to_string()) {
            continue;
        }
        out.push(DashboardLink {
            label,
            href: href.to_string(),
        });
        if out.len() >= limit {
            break;
        }
    }
    Ok(out)
}

/// Bungkus untuk HTML mentah dari jaringan: `Some(links)` bila `html` memang
/// halaman dashboard (penanda Logout), `None` bila bukan — sehingga
/// lapisan FFI tidak perlu bergantung pada `scraper`.
pub fn parse_dashboard(html: &str, limit: usize) -> Option<Vec<DashboardLink>> {
    let doc = Html::parse_document(html);
    let dashboard = is_dashboard(&doc).ok()?;
    if dashboard {
        parse_dashboard_links(&doc, limit).ok()
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    const DASHBOARD: &str = r#"<!DOCTYPE html>
<html><head><title>User Home</title></head><body>
<a href="https://rama.unimal.ac.id">Home</a>
<a href="/cgi/users/home?screen=Items">User Workarea</a>
<a href="https://rama.unimal.ac.id/cgi/users/home?screen=User%3A%3AView">Profile</a>
<a href="/cgi/users/home?screen=User%3A%3ASavedSearches">Saved searches</a>
<a href="/cgi/logout">Logout</a>
<a href="/cgi/users/home?screen=Items">User Workarea</a>
<a href="/view/year/">By Years</a>
</body></html>"#;

    fn parse(html: &str) -> Html {
        Html::parse_document(html)
    }

    #[test]
    fn penanda_dashboard() {
        assert!(is_dashboard(&parse(DASHBOARD)).unwrap());
        let publik = parse("<html><body><a href=\"/view/year/\">By Years</a></body></html>");
        assert!(!is_dashboard(&publik).unwrap());
        // Peran akun berbeda: dashboard tanpa tautan Profile tetap diakui.
        let tanpa_profile = parse("<html><body><a href=\"/cgi/logout\">Logout</a></body></html>");
        assert!(is_dashboard(&tanpa_profile).unwrap());
        // Profile tanpa Logout bukan bukti sesi masuk.
        let tanpa_logout = parse("<a href=\"?screen=User%3A%3AView\">Profil</a>");
        assert!(!is_dashboard(&tanpa_logout).unwrap());
    }

    #[test]
    fn tautan_navigasi_dedupe_dan_batas() {
        let links = parse_dashboard_links(&parse(DASHBOARD), 10).unwrap();
        let labels: Vec<&str> = links.iter().map(|l| l.label.as_str()).collect();
        // "User Workarea" duplikat dibuang; "By Years" bukan URL dashboard
        assert_eq!(
            labels,
            vec!["User Workarea", "Profile", "Saved searches", "Logout"]
        );
        assert!(links[1].href.contains("screen=User%3A%3AView"));

        let dibatasi = parse_dashboard_links(&parse(DASHBOARD), 2).unwrap();
        assert_eq!(dibatasi.len(), 2);
    }

    #[test]
    fn parse_dashboard_dari_html_mentah() {
        let links = parse_dashboard(DASHBOARD, 10).unwrap();
        assert!(links.iter().any(|l| l.label == "Profile"));
        assert!(links.iter().any(|l| l.label == "Logout"));
        // Halaman non-dashboard menghasilkan None — bukan daftar kosong.
        assert!(parse_dashboard("<html><body>halo</body></html>", 10).is_none());
    }
}
