//! Sanitisasi: mengganti semua bentuk data pribadi dengan token redaksi
//! sebelum teks apa pun ditulis ke laporan. Gerbang PII terpisah
//! (`scripts/leak-scan/pii_scan.py`) memeriksa ulang keluaran.

use regex::Regex;

use crate::error::Result;

pub struct Sanitizer {
    email: Regex,
    ipv4: Regex,
    phone: Regex,
    nik: Regex,
    cookie: Regex,
    password: Regex,
    /// Literal rahasia tambahan (mis. nama pengguna uji) sebagai regex huruf-besar-kecil.
    extras: Vec<Regex>,
}

impl Sanitizer {
    pub fn new(extras: Vec<String>) -> Result<Self> {
        Ok(Self {
            email: Regex::new(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}")?,
            ipv4: Regex::new(r"\b(?:\d{1,3}\.){3}\d{1,3}\b")?,
            phone: Regex::new(r"\b(?:\+62|62|0)8[1-9][0-9]{6,11}\b")?,
            nik: Regex::new(r"\b[0-9]{16}\b")?,
            cookie: Regex::new(
                r##"(?i)(\b(?:phpsessid|eprints[_-]?session|csrftoken|sessionid|sid)\b\s*[=:]\s*)[^\s;,&"']+"##,
            )?,
            password: Regex::new(
                r##"(?i)(\b(?:password|passwd|kata_sandi)\b\s*[=:]\s*)[^\s;,&"']+"##,
            )?,
            extras: extras
                .iter()
                .filter(|value| !value.trim().is_empty())
                .map(|value| Regex::new(&format!("(?i){}", regex::escape(value))))
                .collect::<std::result::Result<Vec<_>, _>>()?,
        })
    }

    /// Mengembalikan teks bersih. Semua penggantian dilakukan berurutan.
    pub fn clean(&self, text: &str) -> String {
        let mut out = self.email.replace_all(text, "[SUREL-DIRED]").to_string();
        out = self.ipv4.replace_all(&out, "[IP-DIRED]").to_string();
        out = self.phone.replace_all(&out, "[TELEPON-DIRED]").to_string();
        out = self.nik.replace_all(&out, "[NIK-DIRED]").to_string();
        out = self.cookie.replace_all(&out, "$1[SESI-DIRED]").to_string();
        out = self
            .password
            .replace_all(&out, "$1[SANDI-DIRED]")
            .to_string();
        for extra in &self.extras {
            out = extra.replace_all(&out, "[RAHASIA-DIRED]").to_string();
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn san() -> Result<Sanitizer> {
        Sanitizer::new(vec!["revobayuerlangga".to_string()])
    }

    #[test]
    fn redaksi_email() -> Result<(), crate::error::Error> {
        let s = san()?;
        assert_eq!(
            s.clean("hubungi rama.admin@unimal.ac.id sekarang"),
            "hubungi [SUREL-DIRED] sekarang"
        );
        Ok(())
    }

    #[test]
    fn redaksi_ipv4_bukan_versi_tiga_komponen() -> Result<(), crate::error::Error> {
        let s = san()?;
        assert_eq!(
            s.clean("server 10.0.0.8 dan EPrints 3.3.16"),
            "server [IP-DIRED] dan EPrints 3.3.16"
        );
        Ok(())
    }

    #[test]
    fn redaksi_telepon_dan_nik() -> Result<(), crate::error::Error> {
        let s = san()?;
        assert_eq!(s.clean("081234567890"), "[TELEPON-DIRED]");
        assert_eq!(s.clean("3275064502900001"), "[NIK-DIRED]");
        Ok(())
    }

    #[test]
    fn redaksi_sesi_dan_sandi() -> Result<(), crate::error::Error> {
        let s = san()?;
        assert_eq!(
            s.clean("Cookie: eprints_session=abc123; x=1"),
            "Cookie: eprints_session=[SESI-DIRED]; x=1"
        );
        assert_eq!(s.clean("password=rahasia123"), "password=[SANDI-DIRED]");
        Ok(())
    }

    #[test]
    fn redaksi_literal_tambahan_huruf_besar_kecil() -> Result<(), crate::error::Error> {
        let s = san()?;
        assert_eq!(
            s.clean("User RevoBayuerlangga login"),
            "User [RAHASIA-DIRED] login"
        );
        assert_eq!(s.clean("revobayuerlangga@domain.test"), "[SUREL-DIRED]");
        Ok(())
    }
}
