//! Struktur dashboard akun — **hanya struktur**: penanda halaman dan
//! tautan navigasi. Tanpa nilai data pribadi (aturan: isi terautentikasi
//! tidak diekstrak ke laporan/UI di fase ini).
//!
//! Dasar [HASIL-INSPEKSI] `docs/rea/rama/09-dashboard.md`: URL
//! `/cgi/users/home` (200 dengan autentikasi), penanda Logout (`/cgi/logout`)
//! dan Profile (`screen=User%3A%3AView`).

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

/// Penanda struktural dashboard: ada tautan Logout **dan** Profile.
pub fn is_dashboard(doc: &Html) -> Result<bool> {
    let anchor = sel("a")?;
    let mut logout = false;
    let mut profile = false;
    for element in doc.select(&anchor) {
        let href = element.value().attr("href").unwrap_or_default();
        if href.contains("/cgi/logout") {
            logout = true;
        }
        if href.contains("screen=User%3A%3AView") {
            profile = true;
        }
        if logout && profile {
            break;
        }
    }
    Ok(logout && profile)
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
    }

    #[test]
    fn tautan_navigasi_dedupe_dan_batas() {
        let links = parse_dashboard_links(&parse(DASHBOARD), 10).unwrap();
        let labels: Vec<&str> = links.iter().map(|l| l.label.as_str()).collect();
        // "User Workarea" duplikat dibuang; "By Years" bukan URL dashboard
        assert_eq!(
            labels,
            vec![
                "User Workarea",
                "Profile",
                "Saved searches",
                "Logout"
            ]
        );
        assert!(links[1].href.contains("screen=User%3A%3AView"));

        let dibatasi = parse_dashboard_links(&parse(DASHBOARD), 2).unwrap();
        assert_eq!(dibatasi.len(), 2);
    }
}
