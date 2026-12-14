//! Fuzz parser jelajah: kategori, anak tahun, daftar eprint, tautan dokumen.

#![no_main]
use libfuzzer_sys::fuzz_target;
use rama_browse::{
    parse_category_list, parse_document_links, parse_eprint_list, parse_year_children, Category,
};
use scraper::Html;

fuzz_target!(|data: &[u8]| {
    let teks = String::from_utf8_lossy(data);
    let doc = Html::parse_document(&teks);
    let dasar_tahun = "https://rama.unimal.ac.id/view/year/";
    let _ = parse_category_list(&doc, dasar_tahun, Category::Year);
    let _ = parse_year_children(&doc, dasar_tahun);
    let _ = parse_eprint_list(&doc, 50);
    let _ = parse_document_links(&doc, "https://rama.unimal.ac.id/id/eprint/1/", 20);
});
