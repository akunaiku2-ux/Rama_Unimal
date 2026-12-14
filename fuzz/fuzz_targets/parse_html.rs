//! Fuzz parser HTML inti (rama-parse) dengan input sembarang.
//! Kebijakan §13.2: parser tidak boleh panik pada input apa pun.

#![no_main]
use libfuzzer_sys::fuzz_target;
use rama_parse::{forms, headings, links, page_title};
use scraper::Html;

fuzz_target!(|data: &[u8]| {
    let teks = String::from_utf8_lossy(data);
    let doc = Html::parse_document(&teks);
    let _ = page_title(&doc);
    let _ = links(&doc, "a[href]", 50);
    let _ = forms(&doc);
    let _ = headings(&doc, 20);
});
