//! Fuzz parser RSS/fplatest + deteksi batas limit-2000 (rama-browse).

#![no_main]
use libfuzzer_sys::fuzz_target;
use rama_browse::{batas_terlampaui, extract_count, parse_fplatest, parse_rss_list};

fuzz_target!(|data: &[u8]| {
    let teks = String::from_utf8_lossy(data);
    let _ = parse_rss_list(&teks, 20);
    let _ = batas_terlampaui(&teks);
    let _ = extract_count(&teks);
    let _ = parse_fplatest(&teks, "https://rama.unimal.ac.id/");
});
