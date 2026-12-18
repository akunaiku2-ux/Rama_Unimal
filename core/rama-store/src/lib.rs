//! Penyimpanan lokal **item tersimpan** — satu berkas JSON per karya.
//!
//! Keputusan D-018: tanpa database native (rusqlite dkk. menambah dependensi
//! native & audit); JSON cukup untuk skala penyimpanan per pengguna. Penulisan
//! atomik (tmp lalu rename) agar berkas tidak setengah jadi saat crash.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

use rama_types::ItemSummary;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("IO: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON: {0}")]
    Json(#[from] serde_json::Error),

    #[error("id tidak aman untuk nama berkas: {0}")]
    InvalidId(String),
}

pub type Result<T> = std::result::Result<T, Error>;

/// Penyimpanan berakar pada satu direktori (dibuat saat menulis).
#[derive(Debug, Clone)]
pub struct Store {
    root: PathBuf,
}

impl Store {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    fn items_dir(&self) -> PathBuf {
        self.root.join("items")
    }

    fn item_path(&self, id: &str) -> Result<PathBuf> {
        validate_id(id)?;
        Ok(self.items_dir().join(format!("{id}.json")))
    }

    /// Simpan (timpa) satu item — penulisan atomik.
    pub fn save_item(&self, item: &ItemSummary) -> Result<()> {
        let path = self.item_path(&item.id)?;
        let dir = self.items_dir();
        fs::create_dir_all(&dir)?;
        let data = serde_json::to_vec_pretty(item)?;
        write_atomic(&path, &data)
    }

    /// Muat satu item; `None` bila belum ada.
    pub fn load_item(&self, id: &str) -> Result<Option<ItemSummary>> {
        let path = self.item_path(id)?;
        if !path.exists() {
            return Ok(None);
        }
        let data = fs::read(path)?;
        Ok(Some(serde_json::from_slice(&data)?))
    }

    /// Daftar semua item tersimpan, terurut menurut id.
    pub fn list_items(&self) -> Result<Vec<ItemSummary>> {
        let dir = self.items_dir();
        if !dir.exists() {
            return Ok(Vec::new());
        }
        let mut out: Vec<ItemSummary> = Vec::new();
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let data = fs::read(&path)?;
            out.push(serde_json::from_slice(&data)?);
        }
        out.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(out)
    }

    /// Hapus satu item; `false` bila tidak ada.
    pub fn remove_item(&self, id: &str) -> Result<bool> {
        let path = self.item_path(id)?;
        match fs::remove_file(path) {
            Ok(()) => Ok(true),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(Error::Io(e)),
        }
    }
}

/// Id berkas: hanya ASCII alfanumerik, strip, garis bawah (tolak lintasan path).
fn validate_id(id: &str) -> Result<()> {
    let aman = !id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if aman {
        Ok(())
    } else {
        Err(Error::InvalidId(id.to_string()))
    }
}

/// Tulis via berkas tmp lalu rename (atomik pada sistem berkas yang sama).
fn write_atomic(path: &Path, data: &[u8]) -> Result<()> {
    // Nama sementara unik mencegah dua penulisan item yang sama saling
    // menimpa file .tmp sebelum salah satunya selesai.
    let suffix = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
    let tmp = path.with_extension(format!(
        "json.{}.{}.tmp",
        std::process::id(),
        suffix
    ));
    let mut dibuat = false;
    let hasil = (|| -> std::io::Result<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)?;
        dibuat = true;
        file.write_all(data)?;
        file.sync_all()?;
        fs::rename(&tmp, path)?;
        Ok(())
    })();
    if let Err(error) = hasil {
        if dibuat {
            let _ = fs::remove_file(&tmp);
        }
        return Err(Error::Io(error));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    fn karya(id: &str, judul: &str) -> ItemSummary {
        ItemSummary {
            id: id.to_string(),
            title: judul.to_string(),
            authors: vec!["Penulis Uji".to_string()],
            year: Some(2026),
            subject: None,
        }
    }

    #[test]
    fn simpan_muat_daftar_hapus() {
        let tmp = tempfile::tempdir().unwrap();
        let store = Store::new(tmp.path());

        assert!(store.load_item("110").unwrap().is_none());
        assert!(store.list_items().unwrap().is_empty());

        store.save_item(&karya("110", "Judul Satu")).unwrap();
        store.save_item(&karya("111", "Judul Dua")).unwrap();

        let muat = store.load_item("110").unwrap().unwrap();
        assert_eq!(muat.title, "Judul Satu");
        assert_eq!(muat.year, Some(2026));

        let semua = store.list_items().unwrap();
        assert_eq!(semua.len(), 2);
        assert_eq!(semua[0].id, "110");
        assert_eq!(semua[1].id, "111");

        assert!(store.remove_item("110").unwrap());
        assert!(!store.remove_item("110").unwrap(), "kedua kali = tidak ada");
        assert_eq!(store.list_items().unwrap().len(), 1);
    }

    #[test]
    fn penulisan_serentak_ke_id_yang_sama_tetap_json_valid() {
        let tmp = tempfile::tempdir().unwrap();
        let store = Store::new(tmp.path());
        let mut workers = Vec::new();
        for index in 0..8 {
            let store = store.clone();
            workers.push(std::thread::spawn(move || {
                store.save_item(&karya("110", &format!("Judul {index}")))
            }));
        }
        for worker in workers {
            worker.join().unwrap().unwrap();
        }
        let item = store.load_item("110").unwrap().unwrap();
        assert!(item.title.starts_with("Judul "));
        let files: Vec<_> = fs::read_dir(store.items_dir())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(files.len(), 1, "file sementara harus dibersihkan");
        assert_eq!(files[0].to_string_lossy(), "110.json");
    }

    #[test]
    fn id_tidak_aman_ditolak() {
        let tmp = tempfile::tempdir().unwrap();
        let store = Store::new(tmp.path());
        let panjang = "p".repeat(65);
        let jahat = [
            "",
            "../bocor",
            "a/b",
            "dengan spasi",
            "x\0y",
            panjang.as_str(),
        ];
        for id in jahat {
            let err = store.load_item(id).unwrap_err();
            assert!(
                matches!(err, Error::InvalidId(_)),
                "id {id:?} harus ditolak"
            );
        }
    }

    #[test]
    fn berkas_json_saja_yang_terbaca() {
        let tmp = tempfile::tempdir().unwrap();
        let store = Store::new(tmp.path());
        store.save_item(&karya("1", "A")).unwrap();
        fs::write(store.items_dir().join("sampah.txt"), "bukan json").unwrap();
        let semua = store.list_items().unwrap();
        assert_eq!(semua.len(), 1, "berkas non-json diabaikan");
    }
}
