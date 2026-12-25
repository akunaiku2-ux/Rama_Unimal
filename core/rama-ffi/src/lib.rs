//! Permukaan FFI (UniFFI) antara inti Rust dan aplikasi Android.
//!
//! Aturan:
//! - Tidak ada `panic` yang boleh melintasi batas FFI; setiap kegagalan
//!   dikembalikan sebagai error bertipe (`uniffi::Error`).
//! - DTO yang diekspor harus sederhana (lihat docs/ARCHITECTURE.md).
//! - Unduhan hanya lewat klien sopan `rama-http` (UA, laju, anggaran,
//!   allowlist metode) dan **hanya ke host RAMA** (allowlist ketat).

use std::path::Path;
use std::sync::OnceLock;

use rama_download::Downloaded;
use rama_http::{ClientConfig, MethodPolicy, RamaClient};
use rama_types::CORE_VERSION;

/// Mengembalikan versi semantik inti Rust, mis. "0.1.0".
#[uniffi::export]
pub fn core_version() -> String {
    CORE_VERSION.to_owned()
}

/// Buat BibTeX lokal dari metadata detail; tanpa jaringan dan tanpa data
/// tambahan di luar yang sudah ditampilkan kepada pengguna.
#[uniffi::export]
pub fn cite_bibtex(id: String, title: String, authors: Vec<String>, date: String) -> String {
    let year = date
        .split(|c: char| !c.is_ascii_digit())
        .find(|part| part.len() == 4)
        .and_then(|part| part.parse::<i32>().ok())
        .filter(|year| (1900..=2100).contains(year));
    rama_cite::bibtex(&rama_types::ItemSummary {
        id,
        title,
        authors,
        year,
        subject: None,
    })
}

/// Ringkasan ekstraktif lokal: ambil hingga tiga kalimat pertama dan batasi
/// 600 karakter Unicode. Deterministik, tanpa model, jaringan, atau telemetri.
#[uniffi::export]
pub fn summarize_abstract(text: String) -> String {
    let clean = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut summary = String::new();
    let mut sentences = 0;
    for ch in clean.chars().take(600) {
        summary.push(ch);
        if matches!(ch, '.' | '!' | '?') {
            sentences += 1;
            if sentences == 3 {
                break;
            }
        }
    }
    if summary.chars().count() < clean.chars().count() && !summary.ends_with(['.', '!', '?']) {
        summary.push('…');
    }
    summary
}

/// Galat FFI — varian satuan agar aman melintasi batas UniFFI.
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum FfiError {
    #[error("Alamat berkas tidak diizinkan aplikasi.")]
    UrlNotAllowed,
    #[error("Tidak dapat tersambung ke server. Periksa jaringan WiFi, lalu coba lagi.")]
    Network,
    #[error("Server terlalu lama merespons — jaringan tersendat. Coba lagi.")]
    Timeout,
    #[error(
        "Nama server belum ditemukan di jaringan ini. Pastikan WiFi terhubung, lalu coba lagi."
    )]
    Dns,
    #[error("Sertifikat server ditolak — periksa tanggal & jam perangkat, lalu coba lagi.")]
    Sertifikat,
    #[error("Server mengirim halaman yang tak terduga, bukan data. Coba lagi nanti.")]
    BukanData,
    #[error("Data dari server tidak terbaca lengkap. Coba lagi.")]
    DataRusak,
    #[error("Gagal menulis berkas — periksa penyimpanan perangkat.")]
    Io,
    #[error("Server menolak permintaan ini. Coba lagi nanti.")]
    HttpStatus,
    #[error("Terlalu banyak permintaan — jeda sebentar, lalu coba lagi.")]
    Budget,
    #[error("Gagal menyiapkan koneksi aplikasi. Coba lagi.")]
    Internal,
}

impl From<rama_http::Error> for FfiError {
    fn from(err: rama_http::Error) -> Self {
        match err {
            rama_http::Error::Http(_) | rama_http::Error::GateClosed => FfiError::Network,
            rama_http::Error::Timeout => FfiError::Timeout,
            rama_http::Error::Dns => FfiError::Dns,
            rama_http::Error::Tls => FfiError::Sertifikat,
            rama_http::Error::Io(_) => FfiError::Io,
            rama_http::Error::MethodNotAllowed(_) => FfiError::Network,
            rama_http::Error::BudgetExceeded(_) => FfiError::Budget,
            rama_http::Error::HttpStatus { .. } => FfiError::HttpStatus,
        }
    }
}

impl From<rama_download::Error> for FfiError {
    fn from(err: rama_download::Error) -> Self {
        match err {
            rama_download::Error::Http(e) => e.into(),
            rama_download::Error::Io(_) => FfiError::Io,
            rama_download::Error::HttpStatus(_) => FfiError::HttpStatus,
        }
    }
}

/// Hasil unduhan yang berhasil (DTO sederhana untuk Kotlin).
#[derive(Debug, Clone, uniffi::Record)]
pub struct DownloadedDoc {
    pub path: String,
    pub bytes: u64,
    pub content_type: Option<String>,
}

/// User-agent aplikasi — satu sumber untuk semua klien (D-017).
fn ua_aplikasi() -> String {
    format!(
        "RamaUnimalMobile/{} (+{}; klien tidak resmi)",
        env!("CARGO_PKG_VERSION"),
        env!("CARGO_PKG_REPOSITORY")
    )
}

/// Klien sopan proses-satu: dibangun sekali, dipakai semua unduhan
/// (maks. 2 permintaan bersamaan & jarak laju dipegang `rama-http`).
fn klien() -> Result<&'static RamaClient, FfiError> {
    static KLIEN: OnceLock<std::result::Result<RamaClient, ()>> = OnceLock::new();
    let init = KLIEN.get_or_init(|| {
        let mut config = ClientConfig::new(ua_aplikasi());
        // D-031: klien statis ini hidup seumur proses — anggaran bawaan 60
        // (yang juga menghitung percobaan GAGAL) pernah menguncinya selamanya
        // sehingga semua unduhan berikutnya selalu gagal. Sopan tetap dipegang:
        // jarak laju 1100 ms, maks 2 permintaan bersamaan, GET-only.
        config.budget = usize::MAX;
        RamaClient::new(MethodPolicy::ReadOnly, config).map_err(|_| ())
    });
    init.as_ref().map_err(|_| FfiError::Internal)
}

/// Allowlist host unduhan: hanya RAMA (HTTPS). Pada uji unit diizinkan
/// juga server lokal in-process (`cfg!(test)`).
fn url_diizinkan(url: &str) -> bool {
    if cfg!(test) {
        return url.starts_with("https://rama.unimal.ac.id/")
            || url.starts_with("http://127.0.0.1");
    }
    url.starts_with("https://rama.unimal.ac.id/")
}

/// Naikkan `http://rama.unimal.ac.id/…` → HTTPS (tautan lama di halaman
/// server tak boleh membuat unduhan/layar gagal — D-033).
fn normalisasi_url(url: &str) -> String {
    if let Some(sisa) = url.strip_prefix("http://rama.unimal.ac.id/") {
        return format!("https://rama.unimal.ac.id/{sisa}");
    }
    url.to_string()
}

/// Baca JSON dari respons: halaman HTML (alih-an/login/WAF) = [FfiError::BukanData],
/// JSON tak lengkap/rusak = [FfiError::DataRusak] (D-033).
fn json_dari_teks(body: &str) -> Result<serde_json::Value, FfiError> {
    if body.trim_start().starts_with('<') {
        return Err(FfiError::BukanData);
    }
    serde_json::from_str(body).map_err(|_| FfiError::DataRusak)
}

/// Unduh satu berkas (mis. PDF) ke `dest_path` — GET sopan, tulis atomik.
/// Hanya host `https://rama.unimal.ac.id/` yang diizinkan.
#[uniffi::export(async_runtime = "tokio")]
pub async fn download_document(url: String, dest_path: String) -> Result<DownloadedDoc, FfiError> {
    let url = normalisasi_url(&url);
    if !url_diizinkan(&url) {
        return Err(FfiError::UrlNotAllowed);
    }
    let klien = klien()?;
    let dest = Path::new(&dest_path);
    let hasil: Downloaded = rama_download::download(klien, &url, dest).await?;
    Ok(DownloadedDoc {
        path: hasil.path.to_string_lossy().into_owned(),
        bytes: hasil.bytes,
        content_type: hasil.content_type,
    })
}

/// Tautan navigasi dashboard (label + href) untuk UI Kotlin — baca-saja.
#[derive(Debug, Clone, uniffi::Record)]
pub struct DashboardLink {
    pub label: String,
    pub href: String,
}

/// Hasil login dashboard (DTO sederhana untuk Kotlin).
/// `reason` berisi data, bukan nama exception UniFFI: `""` bila `ok`,
/// atau salah satu `"auth" | "network" | "budget" | "internal"`.
#[derive(Debug, Clone, uniffi::Record)]
pub struct LoginOutcome {
    pub ok: bool,
    pub reason: String,
    pub links: Vec<DashboardLink>,
}

impl From<rama_auth::Error> for FfiError {
    fn from(err: rama_auth::Error) -> Self {
        match err {
            rama_auth::Error::Http(e) => e.into(),
        }
    }
}

/// URL dashboard akun (konstan — UI tidak pernah memberi URL, jadi
/// allowlist host tidak relevan untuk alur ini).
const DASHBOARD_URL: &str = "https://rama.unimal.ac.id/cgi/users/home";

/// Klien login sesi-satu: kredensial hanya menempel pada klien ini dan
/// hidup selama satu panggilan `login_dashboard` — tidak pernah disimpan
/// di klien bersama `klien()` dan tidak pernah dicetak.
fn klien_login() -> Result<RamaClient, FfiError> {
    let config = ClientConfig::new(ua_aplikasi());
    RamaClient::new(MethodPolicy::LoginOnly, config).map_err(|_| FfiError::Internal)
}

/// Peta kegagalan ke alasan data untuk UI (dipakai `LoginOutcome::reason`).
fn alasan_dari(err: FfiError) -> &'static str {
    match err {
        FfiError::Budget => "budget",
        FfiError::Network
        | FfiError::Timeout
        | FfiError::Dns
        | FfiError::Sertifikat
        | FfiError::BukanData
        | FfiError::DataRusak
        | FfiError::Io
        | FfiError::HttpStatus => "network",
        FfiError::UrlNotAllowed | FfiError::Internal => "internal",
    }
}

/// Alur login inti ke `url` — dipakai ekspor (URL prod) dan uji (server lokal).
async fn login_dashboard_to(url: &str, username: &str, password: &str) -> LoginOutcome {
    let gagal = |reason: &str| LoginOutcome {
        ok: false,
        reason: reason.to_string(),
        links: Vec::new(),
    };
    let mut client = match klien_login() {
        Ok(c) => c,
        Err(e) => return gagal(alasan_dari(e)),
    };
    let (outcome, body) = match rama_auth::login(&mut client, username, password, url).await {
        Ok(v) => v,
        Err(e) => return gagal(alasan_dari(e.into())),
    };
    match outcome {
        rama_auth::AuthOutcome::Accepted => match rama_account::parse_dashboard(&body, 12) {
            Some(links) => LoginOutcome {
                ok: true,
                reason: String::new(),
                links: links
                    .into_iter()
                    .map(|l| DashboardLink {
                        label: l.label,
                        href: l.href,
                    })
                    .collect(),
            },
            // 200 tetapi bukan halaman dashboard — keadaan tak terduga.
            None => gagal("internal"),
        },
        // Tantangan Basic / pengalihan: kredensial ditolak atau belum sah.
        rama_auth::AuthOutcome::ChallengeBasic | rama_auth::AuthOutcome::Redirected(_) => {
            gagal("auth")
        }
        rama_auth::AuthOutcome::Other(401) | rama_auth::AuthOutcome::Other(403) => gagal("auth"),
        rama_auth::AuthOutcome::Other(_) => gagal("network"),
    }
}

/// Login akun RAMA (HTTP Basic, D-015 tanpa formulir) lalu kembalikan
/// struktur dashboard **baca-saja** (label + href navigasi saja — tanpa
/// nilai data pribadi). Tidak ada input URL: selalu ke `DASHBOARD_URL`.
#[uniffi::export(async_runtime = "tokio")]
pub async fn login_dashboard(username: String, password: String) -> LoginOutcome {
    login_dashboard_to(DASHBOARD_URL, &username, &password).await
}

// ============================================================================
// Jelajah katalog — data NYATA (F3): pengganti fixture UI.
// ============================================================================

/// Basis URL RAMA (konstan): semua URL jelajah dibangun dari sini; UI
/// hanya memilih kategori/offset, tidak pernah memberi URL bebas.
const BASE_RAMA: &str = "https://rama.unimal.ac.id";

/// Klien jelajah: **segar per panggilan** (D-017 — anggaran 60/klien;
/// panggilan UI berjarak alami; jarak laju 1100 ms berlaku di dalam
/// panggilan; anggaran klien unduhan `klien()` tidak ikut terpakai).
fn klien_jelajah() -> Result<RamaClient, FfiError> {
    let mut config = ClientConfig::new(ua_aplikasi());
    // JSON/teks kecil: timeout10 dtk (gagal cepat; sambungan dibatasi8 dtk
    // oleh connect_timeout default) — Wi-Fi tersendat tak menggantung
    // layar memuat (D-032). Unduhan (klien()) tetap30 dtk.
    config.timeout = std::time::Duration::from_secs(10);
    if cfg!(test) {
        // Uji unit in-process (D-017.3): tanpa jeda antar-percobaan.
        config.min_interval = std::time::Duration::ZERO;
    }
    RamaClient::new(MethodPolicy::ReadOnly, config).map_err(|_| FfiError::Internal)
}

/// GET teks sopan: hanya host yang diizinkan; status non-2xx = HttpStatus.
async fn ambil_teks(client: &RamaClient, url: &str) -> Result<String, FfiError> {
    let url = normalisasi_url(url);
    if !url_diizinkan(&url) {
        return Err(FfiError::UrlNotAllowed);
    }
    let fetched = client.get(&url).await?;
    if !fetched.ok_status() {
        return Err(FfiError::HttpStatus);
    }
    Ok(fetched.body)
}

/// Satu karya untuk daftar jelajah/pencarian (DTO Kotlin).
#[derive(Debug, Clone, uniffi::Record)]
pub struct BrowseItem {
    pub id: String,
    pub title: String,
    pub authors: Vec<String>,
    pub year: Option<i32>,
    pub url: String,
}

/// Entri kategori jelajah (tahun/subjek/divisi/penulis).
#[derive(Debug, Clone, uniffi::Record)]
pub struct CategoryEntry {
    pub label: String,
    pub count: u32,
    pub url: String,
}

/// Baris statistik beranda (unduhan/penulis).
#[derive(Debug, Clone, uniffi::Record)]
pub struct StatLine {
    pub label: String,
    pub url: Option<String>,
    pub count: u32,
}

/// Isi beranda: karya terbaru + top unduhan + top penulis.
#[derive(Debug, Clone, uniffi::Record)]
pub struct HomeFeed {
    pub latest: Vec<BrowseItem>,
    pub top_downloads: Vec<StatLine>,
    pub top_authors: Vec<StatLine>,
}

/// Hasil pencarian + offset halaman berikutnya (bila ada).
#[derive(Debug, Clone, uniffi::Record)]
pub struct SearchPageF {
    pub items: Vec<BrowseItem>,
    pub next_offset: Option<u32>,
}

/// Nama penulis pada detail karya.
#[derive(Debug, Clone, uniffi::Record)]
pub struct AuthorName {
    pub family: String,
    pub given: String,
    pub nidn: String,
    pub nim: String,
}

/// Berkas pada detail karya (tautan unduh — divalidasi ulang saat unduh).
#[derive(Debug, Clone, uniffi::Record)]
pub struct FileRef {
    pub url: String,
    pub filename: String,
    pub mime: String,
    pub format: String,
    pub main: bool,
}

/// Detail karya dari JSON export resmi.
#[derive(Debug, Clone, uniffi::Record)]
pub struct ItemDetail {
    pub id: String,
    pub title: String,
    pub authors: Vec<AuthorName>,
    pub date: String,
    pub abstrak: String,
    pub department: String,
    pub subjects: Vec<String>,
    pub files: Vec<FileRef>,
    pub url: String,
}

/// `ItemSummary` inti → DTO jelajah (URL item dibangun dari basis).
fn karya_dari(base: &str, s: &rama_types::ItemSummary) -> BrowseItem {
    BrowseItem {
        id: s.id.clone(),
        title: s.title.clone(),
        authors: s.authors.clone(),
        year: s.year,
        url: format!("{base}/id/eprint/{}/", s.id),
    }
}

/// Entri kategori inti → DTO kategori.
fn entri_dari(entries: Vec<rama_types::BrowseEntry>) -> Vec<CategoryEntry> {
    entries
        .into_iter()
        .map(|e| CategoryEntry {
            label: e.label,
            count: e.count,
            url: e.href,
        })
        .collect()
}

/// Nama kategori yang dikenal (`category` ekspor).
fn kategori_dari(nama: &str) -> Option<rama_browse::Category> {
    match nama {
        "year" => Some(rama_browse::Category::Year),
        "subjects" => Some(rama_browse::Category::Subjects),
        "divisions" => Some(rama_browse::Category::Divisions),
        "creators" => Some(rama_browse::Category::Creators),
        _ => None,
    }
}

/// Dari halaman view `/view/<tahun|subjek>/<kode>.html` → (view, kode)
/// untuk cadangan exportview RSS — hanya pola yang terverifikasi inspeksi
/// (tahun & subjek; halaman divisi×tahun tidak melebihi batas).
fn kode_exportview(page_url: &str) -> Option<(&'static str, String)> {
    let indeks = page_url.find("/view/")?;
    let rest = &page_url[indeks + "/view/".len()..];
    let rest = rest.split(['?', '#']).next()?;
    let mut bagian = rest.split('/');
    let view = match bagian.next()? {
        "year" => "year",
        "subjects" => "subjects",
        _ => return None,
    };
    let file = bagian.next()?;
    if bagian.next().is_some() {
        return None;
    }
    let kode = file.strip_suffix(".html")?;
    if kode.is_empty()
        || !kode
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return None;
    }
    Some((view, kode.to_string()))
}

/// Beranda nyata: fragment terbaru + top unduhan + top penulis.
async fn browse_home_di(base: &str) -> Result<HomeFeed, FfiError> {
    let client = klien_jelajah()?;
    let url_latest = format!("{base}/cgi/latest_tool?mode=fplatest&mainonly=yes");
    let url_downloads = format!(
        "{base}/cgi/stats/get?datatype=downloads&top=eprint\
         &view=Table&limit=10&range=_ALL_"
    );
    let url_authors = format!(
        "{base}/cgi/stats/get?datatype=downloads&top=authors\
         &view=Table&limit=10&range=_ALL_"
    );
    let latest_html = ambil_teks(&client, &url_latest).await?;
    let downloads_html = ambil_teks(&client, &url_downloads).await?;
    let authors_html = ambil_teks(&client, &url_authors).await?;
    let latest = rama_browse::parse_fplatest(&latest_html, base)
        .iter()
        .map(|s| karya_dari(base, s))
        .collect();
    let top_downloads = rama_browse::parse_stats_table(&downloads_html, base, 10)
        .into_iter()
        .map(|r| StatLine {
            label: r.label,
            url: r.href,
            count: r.count,
        })
        .collect();
    let top_authors = rama_browse::parse_stats_table(&authors_html, base, 10)
        .into_iter()
        .map(|r| StatLine {
            label: r.label,
            url: r.href,
            count: r.count,
        })
        .collect();
    Ok(HomeFeed {
        latest,
        top_downloads,
        top_authors,
    })
}

/// Beranda nyata (fplatest + statistik unduhan & penulis).
#[uniffi::export(async_runtime = "tokio")]
pub async fn browse_home() -> Result<HomeFeed, FfiError> {
    browse_home_di(BASE_RAMA).await
}

/// Indeks kategori: `category` ∈ `year|subjects|divisions|creators`
/// (tautan indeks relatif diresolusi terhadap halaman indeks).
async fn browse_index_di(base: &str, category: &str) -> Result<Vec<CategoryEntry>, FfiError> {
    let Some(cat) = kategori_dari(category) else {
        return Err(FfiError::Internal);
    };
    let client = klien_jelajah()?;
    let url = rama_browse::category_index_url(base, cat).map_err(|_| FfiError::Internal)?;
    let body = ambil_teks(&client, &url).await?;
    let doc = scraper::Html::parse_document(&body);
    let entries =
        rama_browse::parse_category_list(&doc, &url, cat).map_err(|_| FfiError::DataRusak)?;
    Ok(entri_dari(entries))
}

/// Entri indeks kategori jelajah.
#[uniffi::export(async_runtime = "tokio")]
pub async fn browse_index(category: String) -> Result<Vec<CategoryEntry>, FfiError> {
    browse_index_di(BASE_RAMA, &category).await
}

/// Tahun-tahun pada halaman hub divisi (`/view/divisions/<slug>/`).
async fn browse_division_years_di(page_url: &str) -> Result<Vec<CategoryEntry>, FfiError> {
    let client = klien_jelajah()?;
    let body = ambil_teks(&client, page_url).await?;
    let doc = scraper::Html::parse_document(&body);
    let entries =
        rama_browse::parse_year_children(&doc, page_url).map_err(|_| FfiError::DataRusak)?;
    Ok(entri_dari(entries))
}

/// Daftar tahun anak divisi (tautan relatif `YYYY.html` diresolusi
/// terhadap halaman hub-nya).
#[uniffi::export(async_runtime = "tokio")]
pub async fn browse_division_years(page_url: String) -> Result<Vec<CategoryEntry>, FfiError> {
    browse_division_years_di(&page_url).await
}

/// Daftar karya halaman view (subjek/tahun/divisi×tahun/penulis).
/// Halaman yang melebihi batas server (2000) dialihkan ke exportview RSS
/// bila polanya terverifikasi; `limit` dibatasi 500.
async fn browse_list_di(
    base: &str,
    page_url: &str,
    limit: u32,
) -> Result<Vec<BrowseItem>, FfiError> {
    let client = klien_jelajah()?;
    let body = ambil_teks(&client, page_url).await?;
    let batas = limit.min(500) as usize;
    if rama_browse::batas_terlampaui(&body) {
        let Some((view, kode)) = kode_exportview(page_url) else {
            return Err(FfiError::HttpStatus);
        };
        let rss_url =
            rama_browse::exportview_rss_url(base, view, &kode).map_err(|_| FfiError::Internal)?;
        let xml = ambil_teks(&client, &rss_url).await?;
        let items = rama_browse::parse_rss_list(&xml, batas);
        return Ok(items.iter().map(|s| karya_dari(base, s)).collect());
    }
    let doc = scraper::Html::parse_document(&body);
    let items = rama_browse::parse_eprint_list(&doc, batas).map_err(|_| FfiError::DataRusak)?;
    Ok(items.iter().map(|s| karya_dari(base, s)).collect())
}

/// Daftar karya pada suatu halaman view (dengan fallback RSS bila perlu).
#[uniffi::export(async_runtime = "tokio")]
pub async fn browse_list(page_url: String, limit: u32) -> Result<Vec<BrowseItem>, FfiError> {
    browse_list_di(BASE_RAMA, &page_url, limit).await
}

/// Daftar tahun penuh via exportview RSS (halaman view melebihi batas).
async fn browse_year_di(base: &str, year: &str) -> Result<Vec<BrowseItem>, FfiError> {
    if year.len() != 4 || !year.chars().all(|c| c.is_ascii_digit()) {
        return Err(FfiError::Internal);
    }
    let client = klien_jelajah()?;
    let url = rama_browse::year_rss_url(base, year).map_err(|_| FfiError::Internal)?;
    let xml = ambil_teks(&client, &url).await?;
    let items = rama_browse::parse_rss_list(&xml, 500);
    Ok(items.iter().map(|s| karya_dari(base, s)).collect())
}

/// Semua karya suatu tahun (RSS exportview — jumlah penuh).
#[uniffi::export(async_runtime = "tokio")]
pub async fn browse_year(year: String) -> Result<Vec<BrowseItem>, FfiError> {
    browse_year_di(BASE_RAMA, &year).await
}

/// Pencarian katalog: `offset` = 0 untuk halaman pertama (20/hal).
async fn search_items_di(base: &str, query: &str, offset: u32) -> Result<SearchPageF, FfiError> {
    if query.trim().is_empty() || query.len() > 200 {
        return Err(FfiError::Internal);
    }
    let client = klien_jelajah()?;
    let url = rama_search::simple_search_url(base, query, Some(offset))
        .map_err(|_| FfiError::Internal)?;
    let body = ambil_teks(&client, &url).await?;
    let doc = scraper::Html::parse_document(&body);
    let page = rama_search::parse_results(&doc, 20).map_err(|_| FfiError::DataRusak)?;
    Ok(SearchPageF {
        items: page.items.iter().map(|s| karya_dari(base, s)).collect(),
        next_offset: page.next_offset,
    })
}

/// Pencarian katalog RAMA (halaman per halaman).
#[uniffi::export(async_runtime = "tokio")]
pub async fn search_items(query: String, offset: u32) -> Result<SearchPageF, FfiError> {
    search_items_di(BASE_RAMA, &query, offset).await
}

/// Ambil teks string dari JSON (bila bukan string → "").
fn teks(n: &serde_json::Value, kunci: &str) -> String {
    n.get(kunci)
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string()
}

/// Daftar teks longgar: array string ATAU array objek (name/title/label).
fn daftar_teks(n: &serde_json::Value, kunci: &str) -> Vec<String> {
    let Some(arr) = n.get(kunci).and_then(|v| v.as_array()) else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(|v| {
            if let Some(s) = v.as_str() {
                return Some(s.to_string());
            }
            ["name", "title", "label"]
                .iter()
                .find_map(|k| v.get(*k).and_then(|x| x.as_str()))
                .map(|s| s.to_string())
        })
        .filter(|s| !s.is_empty())
        .collect()
}

/// Nilai boolean longgar (`true` / "yes" / "1").
fn ya(n: &serde_json::Value, kunci: &str) -> bool {
    match n.get(kunci) {
        Some(serde_json::Value::Bool(b)) => *b,
        Some(serde_json::Value::String(s)) => s == "yes" || s == "1",
        _ => false,
    }
}

/// Teks tunggal longgar: string, atau objek name/title, atau array sederhana.
fn teks_longgar(n: &serde_json::Value, kunci: &str) -> String {
    match n.get(kunci) {
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(v @ serde_json::Value::Object(_)) => {
            let nama = teks(v, "name");
            if nama.is_empty() {
                teks(v, "title")
            } else {
                nama
            }
        }
        Some(serde_json::Value::Array(_)) => daftar_teks(n, kunci).join(", "),
        _ => String::new(),
    }
}

/// Bangun `ItemDetail` dari nilai JSON export (longgar terhadap bentuk).
fn detail_dari_json(base: &str, id: &str, n: &serde_json::Value) -> ItemDetail {
    let authors = n
        .get("creators")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .map(|c| {
                    let nama = c.get("name").cloned().unwrap_or(serde_json::Value::Null);
                    AuthorName {
                        family: teks(&nama, "family"),
                        given: teks(&nama, "given"),
                        nidn: teks(&nama, "nidn"),
                        nim: teks(&nama, "nim"),
                    }
                })
                .collect()
        })
        .unwrap_or_default();

    let mut files: Vec<FileRef> = Vec::new();
    if let Some(dokumen) = n.get("documents").and_then(|v| v.as_array()) {
        for d in dokumen {
            let Some(fils) = d.get("files").and_then(|v| v.as_array()) else {
                continue;
            };
            for f in fils {
                let uri = teks(f, "uri");
                if uri.is_empty() {
                    continue;
                }
                let url = if let Some(sisa) = uri.strip_prefix('/') {
                    format!("{base}/{sisa}")
                } else if uri.starts_with("http://") || uri.starts_with("https://") {
                    uri.clone()
                } else {
                    continue;
                };
                let filename = uri.rsplit('/').next().unwrap_or_default().to_string();
                files.push(FileRef {
                    url,
                    filename,
                    mime: teks(f, "mime_type"),
                    format: teks(f, "format"),
                    main: ya(f, "main"),
                });
            }
        }
    }

    ItemDetail {
        id: id.to_string(),
        title: teks(n, "title"),
        authors,
        date: teks(n, "date"),
        abstrak: teks(n, "abstract"),
        department: teks_longgar(n, "department"),
        subjects: daftar_teks(n, "subjects"),
        files,
        url: format!("{base}/id/eprint/{id}/"),
    }
}

/// Detail karya dari JSON export (judul/penulis/abstrak/berkas unduh).
async fn item_detail_di(base: &str, id: &str) -> Result<ItemDetail, FfiError> {
    if id.is_empty() || id.len() > 16 || !id.chars().all(|c| c.is_ascii_digit()) {
        return Err(FfiError::Internal);
    }
    let client = klien_jelajah()?;
    let url = format!("{base}/cgi/export/eprint/{id}/JSON/rama_unimal-eprint-{id}.json");
    let body = ambil_teks(&client, &url).await?;
    let nilai: serde_json::Value = json_dari_teks(&body)?;
    Ok(detail_dari_json(base, id, &nilai))
}

/// Detail satu karya (JSON export resmi RAMA).
#[uniffi::export(async_runtime = "tokio")]
pub async fn item_detail(id: String) -> Result<ItemDetail, FfiError> {
    item_detail_di(BASE_RAMA, &id).await
}

uniffi::setup_scaffolding!();

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use std::future::Future;
    use std::task::{Context, Poll, Waker};
    use std::time::{Duration, Instant};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    #[test]
    fn sitasi_bibtex_ffi_memakai_metadata_detail() {
        let out = cite_bibtex(
            "18020".to_string(),
            "Judul {Karya}".to_string(),
            vec!["Taqwa, Heru".to_string()],
            "2026-12-25".to_string(),
        );
        assert!(out.starts_with("@misc{eprint18020,"));
        assert!(out.contains("title = {Judul Karya},"));
        assert!(out.contains("author = {Taqwa, Heru},"));
        assert!(out.contains("year = {2026},"));

        let tanpa_tahun = cite_bibtex(
            "1".to_string(),
            "Panduan".to_string(),
            Vec::new(),
            "tidak diketahui".to_string(),
        );
        assert!(!tanpa_tahun.contains("year ="));
    }

    #[test]
    fn ringkasan_abstrak_lokal_terbatas() {
        assert_eq!(
            summarize_abstract("Kalimat satu. Kalimat dua! Kalimat tiga? Keempat.".to_string()),
            "Kalimat satu. Kalimat dua! Kalimat tiga?"
        );
        let panjang = "kata ".repeat(200);
        let result = summarize_abstract(panjang);
        assert!(result.chars().count() <= 601);
        assert!(result.ends_with('…'));
    }

    #[test]
    fn semua_ekspor_async_menyatakan_runtime_tokio() {
        let source = include_str!("lib.rs");
        let mut previous = "";
        let mut count = 0;
        for line in source.lines() {
            if line.trim_start().starts_with("pub async fn ") {
                assert_eq!(
                    previous.trim(),
                    r#"#[uniffi::export(async_runtime = "tokio")]"#,
                    "ekspor async tanpa runtime: {}",
                    line.trim(),
                );
                count += 1;
            }
            previous = line;
        }
        assert_eq!(count, 9);
    }

    #[test]
    fn future_ffi_dipoll_dari_thread_tanpa_reactor_tokio() {
        std::thread::spawn(|| {
            assert!(tokio::runtime::Handle::try_current().is_err());
            let waker = Waker::noop();
            let mut cx = Context::from_waker(waker);
            let mut bare = Box::pin(async { tokio::time::sleep(Duration::from_millis(5)).await });
            let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let _ = bare.as_mut().poll(&mut cx);
            }));
            assert!(panic.is_err());

            let mut wrapped = std::pin::pin!(uniffi::deps::async_compat::Compat::new(async {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }));
            let deadline = Instant::now() + Duration::from_secs(2);
            loop {
                if let Poll::Ready(()) = wrapped.as_mut().poll(&mut cx) {
                    break;
                }
                assert!(
                    Instant::now() < deadline,
                    "reactor FFI tidak membangunkan future"
                );
                std::thread::sleep(Duration::from_millis(1));
            }
        })
        .join()
        .unwrap();
    }

    fn block_on<F: std::future::Future>(f: F) -> F::Output {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(f)
    }

    async fn serve(status: &'static str, body: &'static [u8]) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            if let Ok((mut sock, _)) = listener.accept().await {
                let mut buf = vec![0u8; 16384];
                let _ = sock.read(&mut buf).await;
                let head = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/pdf\r\nConnection: close\r\nContent-Length: {}\r\n\r\n",
                    body.len()
                );
                let _ = sock.write_all(head.as_bytes()).await;
                let _ = sock.write_all(body).await;
                let _ = sock.shutdown().await;
            }
        });
        format!("http://{addr}")
    }

    #[test]
    fn unduh_lokal_berhasil() {
        block_on(async {
            let isi: &[u8] = b"%PDF-1.4 uji F5";
            let base = serve("200 OK", isi).await;
            let tmp = tempfile::tempdir().unwrap();
            let dest = tmp.path().join("contoh.pdf");
            let hasil = download_document(
                format!("{base}/id/eprint/1/1/contoh.pdf"),
                dest.to_string_lossy().into_owned(),
            )
            .await
            .unwrap();
            assert_eq!(hasil.bytes, isi.len() as u64);
            assert_eq!(hasil.content_type.as_deref(), Some("application/pdf"));
            assert_eq!(std::fs::read(&dest).unwrap(), isi);
        });
    }

    #[test]
    fn host_luar_ditolak_tanpa_jaringan() {
        block_on(async {
            let err = download_document(
                "https://contoh.test/x.pdf".to_string(),
                "/tmp/x.pdf".to_string(),
            )
            .await
            .unwrap_err();
            assert!(matches!(err, FfiError::UrlNotAllowed));
            let skema = download_document(
                "ftp://rama.unimal.ac.id/x.pdf".to_string(),
                "/tmp/x.pdf".to_string(),
            )
            .await
            .unwrap_err();
            assert!(matches!(skema, FfiError::UrlNotAllowed));
        });
    }

    #[test]
    fn status_gagal_jadi_galat_bertipe() {
        block_on(async {
            let base = serve("404 Not Found", b"").await;
            let tmp = tempfile::tempdir().unwrap();
            let err = download_document(
                format!("{base}/hilang.pdf"),
                tmp.path().join("hilang.pdf").to_string_lossy().into_owned(),
            )
            .await
            .unwrap_err();
            assert!(matches!(err, FfiError::HttpStatus));
        });
    }

    const DASHBOARD_HTML: &str = r#"<!DOCTYPE html>
<html><head><title>User Home</title></head><body>
<a href="/cgi/users/home?screen=Items">User Workarea</a>
<a href="https://rama.unimal.ac.id/cgi/users/home?screen=User%3A%3AView">Profile</a>
<a href="/cgi/logout">Logout</a>
</body></html>"#;

    #[test]
    fn login_sukses_dapat_struktur_dashboard() {
        block_on(async {
            let base = serve("200 OK", DASHBOARD_HTML.as_bytes()).await;
            let url = format!("{base}/cgi/users/home");
            let hasil = login_dashboard_to(&url, "u", "p").await;
            assert!(hasil.ok);
            assert!(hasil.reason.is_empty());
            assert!(hasil.links.iter().any(|l| l.label == "Profile"));
            assert!(hasil.links.iter().any(|l| l.label == "Logout"));
        });
    }

    #[test]
    fn login_ditolak_401_jadi_auth() {
        block_on(async {
            let base = serve("401 Unauthorized", b"").await;
            let url = format!("{base}/cgi/users/home");
            let hasil = login_dashboard_to(&url, "u", "p").await;
            assert!(!hasil.ok);
            assert_eq!(hasil.reason, "auth");
            assert!(hasil.links.is_empty());
        });
    }

    #[test]
    fn login_200_bukan_dashboard_jadi_internal() {
        block_on(async {
            let isi = b"<html><body><a href=\"/view/year/\">By Years</a></body></html>";
            let base = serve("200 OK", isi).await;
            let url = format!("{base}/cgi/users/home");
            let hasil = login_dashboard_to(&url, "u", "p").await;
            assert!(!hasil.ok);
            assert_eq!(hasil.reason, "internal");
        });
    }

    // ===== Jelajah (F3 nyata) =====

    /// Server uji multi-rute in-process (D-017.3): (kunci target, status,
    /// content-type, badan) — permintaan cocok bila target MEMUAT kunci.
    async fn layani(
        rute: Vec<(&'static str, &'static str, &'static str, &'static [u8])>,
    ) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            loop {
                let Ok((mut sock, _)) = listener.accept().await else {
                    break;
                };
                let mut buf = vec![0u8; 16384];
                let Ok(n) = sock.read(&mut buf).await else {
                    break;
                };
                let permintaan = String::from_utf8_lossy(&buf[..n]);
                let target = permintaan.split_whitespace().nth(1).unwrap_or("");
                let cocok = rute.iter().find(|(k, ..)| target.contains(*k));
                let (status, ctype, isi) = match cocok {
                    Some((_, s, c, b)) => (*s, *c, *b),
                    None => ("404 Not Found", "text/plain", &b"tidak ada"[..]),
                };
                let kepala = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nConnection: close\r\nContent-Length: {}\r\n\r\n",
                    isi.len()
                );
                let _ = sock.write_all(kepala.as_bytes()).await;
                let _ = sock.write_all(isi).await;
                let _ = sock.shutdown().await;
            }
        });
        format!("http://{addr}")
    }

    const FPLATEST: &str = r#"<div class="ep_latest_tool_list"><div class="ep_latest_tool_result">
<span class="person_name">Marpaung, Muhammad Aulia Zikri</span> (2026)
<a href="https://rama.unimal.ac.id/id/eprint/24682/"><em>Gambaran Locus Of Control pada Mahasiswa.</em></a>
S1 thesis, Universitas Malikussaleh.
</div></div>"#;

    const STATS_EPRINT: &str = r#"<table class="irstats2_table">
<tr><td class="irstats2_table_cell_order">1.</td>
<td class="irstats2_table_cell_object"><a href="/id/eprint/1/">Panduan RAMA Unimal</a></td>
<td class="irstats2_table_cell_count"><span>525</span></td></tr>
</table>"#;

    const STATS_PENULIS: &str = r#"<table class="irstats2_table">
<tr><td class="irstats2_table_cell_order">1.</td>
<td class="irstats2_table_cell_object">Gartio, Rahmad Pradana Ritonga</td>
<td class="irstats2_table_cell_count"><span>42</span></td></tr>
</table>"#;

    const INDEKS_TAHUN: &str = r#"<div>
<a href="2026.html">2026</a>
<a href="2025.html">2025</a>
<a href="../">Up a level</a>
<a href="/view/year/">By Years</a>
</div>"#;

    const HALAMAN_DIVISI: &str = r#"<div>
<a href="../">Up</a>
<a href="2027.html">2027</a>
<a href="2026.html">2026</a>
</div>"#;

    const ITEM_HTML: &str = r#"<div>
<a href="/id/eprint/9001">Karya Pertama</a>
<a href="/id/eprint/9002">Karya Kedua</a>
</div>"#;

    const LEWAT_BATAS: &str = r#"<div>
The number of items (2001) for this view has exceeded system limits (2000).
</div>"#;

    const RSS_TAHUN: &str = r#"<?xml version="1.0" encoding="utf-8" ?>
<rss version="2.0"><channel>
<item>
  <title>Judul Tahun.</title>
  <link>https://rama.unimal.ac.id/id/eprint/24682/</link>
  <pubDate>Fri, 11 Dec 2026 09:46:16 +0700</pubDate>
  <dc:creator>Marpaung, Muhammad Aulia Zikri</dc:creator>
</item>
</channel></rss>"#;

    const CARI_HTML: &str = r#"<div>
<ol>
<li><a href="/id/eprint/301">Karya Satu</a></li>
<li><a href="/id/eprint/302">Karya Dua</a></li>
</ol>
<a href="/cgi/search/archive/simple?search_offset=20&amp;q=uji">Berikutnya</a>
</div>"#;

    const JSON_DETAIL: &str = r#"{
  "title": "Judul Tesis",
  "date": "2026-05-10",
  "abstract": "Abstrak uji.",
  "department": {"name": "Ekonomi Pembangunan"},
  "subjects": ["T1", "Teknologi"],
  "creators": [
    {"name": {"family": "Marpaung", "given": "M. A.", "nidn": "001", "nim": "123"}}
  ],
  "documents": [
    {"files": [
      {"uri": "/id/eprint/123/1/judul.pdf", "mime_type": "application/pdf",
       "format": "pdf", "main": true}
    ]}
  ]
}"#;

    #[test]
    fn browse_home_susun_feed_nyata() {
        block_on(async {
            let rute = vec![
                ("fplatest", "200 OK", "text/html", FPLATEST.as_bytes()),
                ("eprint", "200 OK", "text/html", STATS_EPRINT.as_bytes()),
                ("authors", "200 OK", "text/html", STATS_PENULIS.as_bytes()),
            ];
            let base = layani(rute).await;
            let feed = browse_home_di(&base).await.unwrap();
            assert_eq!(feed.latest.len(), 1);
            assert_eq!(feed.latest[0].id, "24682");
            assert_eq!(feed.latest[0].year, Some(2026));
            assert!(feed.latest[0].url.starts_with("http://127.0.0.1"));
            assert_eq!(feed.top_downloads[0].count, 525);
            assert_eq!(
                feed.top_downloads[0].url.as_deref(),
                Some(format!("{base}/id/eprint/1/").as_str())
            );
            assert_eq!(feed.top_authors[0].label, "Gartio, Rahmad Pradana Ritonga");
            assert_eq!(feed.top_authors[0].url, None);
        });
    }

    #[test]
    fn browse_index_tahun_relatif() {
        block_on(async {
            let rute = vec![("/year/", "200 OK", "text/html", INDEKS_TAHUN.as_bytes())];
            let base = layani(rute).await;
            let entries = browse_index_di(&base, "year").await.unwrap();
            assert_eq!(entries.len(), 2);
            assert_eq!(entries[0].label, "2026");
            assert_eq!(entries[0].url, format!("{base}/view/year/2026.html"));
            let galat = browse_index_di(&base, "nonsense").await.unwrap_err();
            assert!(matches!(galat, FfiError::Internal));
        });
    }

    #[test]
    fn browse_division_years_relatif() {
        block_on(async {
            let rute = vec![("EKP/", "200 OK", "text/html", HALAMAN_DIVISI.as_bytes())];
            let base = layani(rute).await;
            let url = format!("{base}/view/divisions/EKP/");
            let entries = browse_division_years_di(&url).await.unwrap();
            assert_eq!(entries.len(), 2);
            assert_eq!(entries[0].label, "2027");
            assert_eq!(
                entries[0].url,
                format!("{base}/view/divisions/EKP/2027.html")
            );
        });
    }

    #[test]
    fn browse_list_halaman_biasa() {
        block_on(async {
            let rute = vec![("2026.html", "200 OK", "text/html", ITEM_HTML.as_bytes())];
            let base = layani(rute).await;
            let url = format!("{base}/view/divisions/EKP/2026.html");
            let items = browse_list_di(&base, &url, 50).await.unwrap();
            assert_eq!(items.len(), 2);
            assert_eq!(items[0].id, "9001");
            assert_eq!(items[0].title, "Karya Pertama");
            assert!(items[0].url.starts_with(&format!("{base}/id/eprint/")));
        });
    }

    #[test]
    fn browse_list_lewat_batas_pindah_ke_rss() {
        block_on(async {
            let rute = vec![
                ("2026.html", "200 OK", "text/html", LEWAT_BATAS.as_bytes()),
                ("RSS2", "200 OK", "text/xml", RSS_TAHUN.as_bytes()),
            ];
            let base = layani(rute).await;
            let url = format!("{base}/view/year/2026.html");
            let items = browse_list_di(&base, &url, 50).await.unwrap();
            assert_eq!(items.len(), 1);
            assert_eq!(items[0].id, "24682");
            assert_eq!(items[0].year, Some(2026));
            assert_eq!(items[0].authors, vec!["Marpaung, Muhammad Aulia Zikri"]);
        });
    }

    #[test]
    fn browse_year_rss_dan_validasi() {
        block_on(async {
            let rute = vec![("RSS2", "200 OK", "text/xml", RSS_TAHUN.as_bytes())];
            let base = layani(rute).await;
            let items = browse_year_di(&base, "2026").await.unwrap();
            assert_eq!(items.len(), 1);
            assert_eq!(items[0].id, "24682");
            let galat = browse_year_di(&base, "20x6").await.unwrap_err();
            assert!(matches!(galat, FfiError::Internal));
        });
    }

    #[test]
    fn search_items_offset_dan_berikutnya() {
        block_on(async {
            let rute = vec![("archive", "200 OK", "text/html", CARI_HTML.as_bytes())];
            let base = layani(rute).await;
            let halaman = search_items_di(&base, "uji", 0).await.unwrap();
            assert_eq!(halaman.items.len(), 2);
            assert_eq!(halaman.items[0].id, "301");
            assert_eq!(halaman.next_offset, Some(20));
            let kosong = search_items_di(&base, "  ", 0).await.unwrap_err();
            assert!(matches!(kosong, FfiError::Internal));
        });
    }

    #[test]
    fn item_detail_json_lengkap() {
        block_on(async {
            let rute = vec![("123/JSON", "200 OK", "text/plain", JSON_DETAIL.as_bytes())];
            let base = layani(rute).await;
            let d = item_detail_di(&base, "123").await.unwrap();
            assert_eq!(d.title, "Judul Tesis");
            assert_eq!(d.date, "2026-05-10");
            assert_eq!(d.abstrak, "Abstrak uji.");
            assert_eq!(d.department, "Ekonomi Pembangunan");
            assert_eq!(d.subjects, vec!["T1", "Teknologi"]);
            assert_eq!(d.authors.len(), 1);
            assert_eq!(d.authors[0].family, "Marpaung");
            assert_eq!(d.authors[0].nidn, "001");
            assert_eq!(d.files.len(), 1);
            assert_eq!(d.files[0].mime, "application/pdf");
            assert!(d.files[0].main);
            assert_eq!(d.files[0].filename, "judul.pdf");
            assert_eq!(d.files[0].url, format!("{base}/id/eprint/123/1/judul.pdf"));
            let galat = item_detail_di(&base, "abc").await.unwrap_err();
            assert!(matches!(galat, FfiError::Internal));
        });
    }

    #[test]
    fn jelajah_tolak_host_luar_tanpa_jaringan() {
        block_on(async {
            let galat = browse_list_di(
                "https://rama.unimal.ac.id",
                "https://contoh.test/view/year/2026.html",
                10,
            )
            .await
            .unwrap_err();
            assert!(matches!(galat, FfiError::UrlNotAllowed));
        });
    }

    #[test]
    fn normalisasi_naikkan_http_ke_https() {
        assert_eq!(
            normalisasi_url("http://rama.unimal.ac.id/id/eprint/1/"),
            "https://rama.unimal.ac.id/id/eprint/1/"
        );
        assert_eq!(
            normalisasi_url("https://rama.unimal.ac.id/x"),
            "https://rama.unimal.ac.id/x"
        );
        assert_eq!(
            normalisasi_url("http://contoh.test/"),
            "http://contoh.test/",
            "host lain tak disentuh"
        );
    }

    #[test]
    fn json_tolak_halaman_html() {
        assert!(matches!(
            json_dari_teks("<!DOCTYPE html><html></html>"),
            Err(FfiError::BukanData)
        ));
    }

    #[test]
    fn json_tolak_rusak() {
        assert!(matches!(
            json_dari_teks("{\"a\":"),
            Err(FfiError::DataRusak)
        ));
    }

    #[test]
    fn json_sah() {
        assert!(json_dari_teks("{\"a\":1}").is_ok());
    }

    /// Regresi akar bug perangkat (v1.0.3): future export async dipoll lewat
    /// `rust_future_poll` di thread pemanggil Kotlin **tanpa runtime Tokio** →
    /// panic "there is no reactor running". Codegen
    /// `#[uniffi::export(async_runtime = "tokio")]` membungkus future dengan
    /// `async_compat::Compat` (fallback runtime dibuat on-demand + driver
    /// thread sendiri). Tanpa atribut itu semua fitur jaringan mati di
    /// perangkat meski CI hijau — uji CI berjalan di dalam runtime.
    #[test]
    fn future_async_diluar_runtime_tanpa_compat_panik_dengan_compat_jalan() {
        use std::future::Future;
        use std::task::{Context, Poll, Waker};

        // Waker no-op bawaan std (stabil Rust 1.85; MSRV proyek 1.88) —
        // menggantikan impl `Wake` manual yang ditolak clippy
        // (`manual_noop_waker`). Uji mem-poll manual dalam loop, jadi
        // notifikasi wake memang tidak dibutuhkan.

        // (a) Tanpa Compat → panic saat poll pertama: inilah yang terjadi di
        // perangkat sebelum perbaikan (dokumentasi akar bug, jangan dihapus).
        let tanpa = std::thread::spawn(|| {
            let inner = async {
                tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            };
            let mut fut = std::pin::pin!(inner);
            // Waker::noop() sudah mengembalikan &'static Waker.
            let mut cx = Context::from_waker(Waker::noop());
            let _ = fut.as_mut().poll(&mut cx);
        });
        let hasil = tanpa.join();
        assert!(
            hasil.is_err(),
            "poll tokio di luar runtime wajib panic (akar bug lama)"
        );
        let err = hasil.err().unwrap();
        let pesan = err
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| err.downcast_ref::<&str>().copied())
            .unwrap_or_default();
        assert!(pesan.contains("no reactor"), "panik: {pesan}");

        // (b) Dengan Compat — identik dengan codegen `async_runtime = "tokio"`
        // → fallback runtime dibuat on-demand dan future selesai.
        let dengan = std::thread::spawn(|| {
            let inner = async {
                tokio::time::sleep(std::time::Duration::from_millis(5)).await;
                42
            };
            let mut fut = std::pin::pin!(::uniffi::deps::async_compat::Compat::new(inner));
            let mut cx = Context::from_waker(Waker::noop());
            let mut putaran = 0u32;
            loop {
                match fut.as_mut().poll(&mut cx) {
                    Poll::Ready(v) => break v,
                    Poll::Pending => {
                        putaran += 1;
                        assert!(putaran < 5_000, "Compat tak selesai ~10 dtk");
                        std::thread::sleep(std::time::Duration::from_millis(2));
                    }
                }
            }
        });
        assert_eq!(dengan.join().unwrap(), 42);
    }
}
