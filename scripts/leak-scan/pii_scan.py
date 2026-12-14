#!/usr/bin/env python3
"""Gerbang PII untuk laporan inspeksi RAMA (fase F1).

Pemeriksaan ini berjalan di CI sebelum laporan diunggah atau disimpan ke
outbox. Kegagalan menghentikan job — tidak ada laporan yang berpindah.

Aturan:
  * Temuan hanya dilaporkan sebagai NAMA pola + lokasi berkas/baris.
    Nilai yang cocok tidak pernah dicetak (mencegah kebocoran lewat log).
  * Pola: surel, IPv4, NIK, nomor telepon Indonesia, sesi/kuki, penugasan
    sandi, mentah HTML, serta nilai RAMA_TEST_USER bila tersedia.

Pemakaian:
  python3 scripts/leak-scan/pii_scan.py <berkas-atau-direktori>...
  python3 scripts/leak-scan/pii_scan.py --selftest
"""

from __future__ import annotations

import base64
import os
import re
import sys
from urllib.parse import quote, quote_plus
from pathlib import Path

PATTERNS: list[tuple[str, re.Pattern[str]]] = [
    ("SUREL", re.compile(r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}")),
    ("IPV4", re.compile(r"\b(?:\d{1,3}\.){3}\d{1,3}\b")),
    ("NIK", re.compile(r"\b\d{16}\b")),
    ("ANGKA_IDENTITAS", re.compile(r"\b\d{8,12}\b")),
    ("TELEPON_ID", re.compile(r"\b(?:\+62|62|0)8[1-9]\d{6,11}\b")),
    ("SESI_KUKI", re.compile(r"(?i)\b(?:phpsessid|eprints[_-]?session|csrftoken|sessionid)\s*[=:]")),
    ("SANDI", re.compile(r"(?i)\b(?:password|passwd|kata_sandi)\b\s*[=:]")),
    ("HTML_MENTAH", re.compile(r"(?i)<!doctype\s+html|<html[\s>]")),
]

TEXT_SUFFIXES = {".md", ".txt", ".json", ".xml", ".csv", ".html", ".htm", ".rss", ".atom"}
EVIDENCE = re.compile(r"(?:\brun\s+(?:(?:CI|autentikasi|publik|public|auth)\s+)?(?:\*\*|`)?|actions/runs/|Content-Length:\s*)[0-9]{8,12}\b", re.IGNORECASE)

MAX_HITS = 10


def extra_patterns() -> list[tuple[str, re.Pattern[str]]]:
    """Nilai rahasia dari lingkungan (mis. nama pengguna uji) — dicocokkan,
    tidak pernah ditampilkan."""
    patterns: list[tuple[str, re.Pattern[str]]] = []
    for var in ("RAMA_TEST_USER", "RAMA_TEST_PASS"):
        value = os.environ.get(var, "").strip()
        if value:
            raw = value.encode()
            variants = {value, value.lower(), value.upper(), base64.b64encode(raw).decode(), base64.urlsafe_b64encode(raw).decode().rstrip("="), quote(value, safe=""), quote_plus(value)}
            for variant in variants:
                if variant:
                    patterns.append((f"LINGKUNGAN_{var}", re.compile(re.escape(variant), re.IGNORECASE)))
    return patterns


def scan_text(text: str, patterns: list[tuple[str, re.Pattern[str]]]) -> list[tuple[int, str]]:
    hits: list[tuple[int, str]] = []
    for line_no, line in enumerate(text.splitlines(), start=1):
        line = EVIDENCE.sub("<bukti>", line)
        for name, pattern in patterns:
            if pattern.search(line):
                hits.append((line_no, name))
                if len(hits) >= MAX_HITS:
                    return hits
    return hits


def collect_files(paths: list[str]) -> list[Path]:
    files: list[Path] = []
    for raw in paths:
        path = Path(raw)
        if path.is_dir():
            for child in sorted(path.rglob("*")):
                if child.is_file() and child.suffix.lower() in TEXT_SUFFIXES:
                    files.append(child)
        elif path.is_file():
            files.append(path)
    return files


def selftest() -> int:
    """Uji internal: pola harus menangkap sampel dan loloskan yang bersih."""
    cases: list[tuple[str, str, bool]] = [
        ("email", "hubungi rama.admin@unimal.ac.id", True),
        ("ip", "server 10.0.0.8 aktif", True),
        ("nik", "nik 3275064502900001", True),
        ("telepon", "telepon 081234567890", True),
        ("sesi", "eprints_session=abc123", True),
        ("sandi", "password: terbuka", True),
        ("html", "<!DOCTYPE html><html>", True),
        ("bersih", "judul dokumen dan tahun 2024", False),
        ("versi", "EPrints 3.3.16 rama", False),
        ("identitas", "id 12345678", True),
        ("bukti_ci", "run 49230624603", False),
        ("bukti_ci_markdown", "run **49230624603**", False),
        ("bukti_ci_label", "run CI **49230624603**", False),
        ("bukti_auth_label", "run autentikasi **49230624603**", False),
        ("panjang_berkas", "Content-Length: 12345678", False),
    ]
    failures = 0
    for label, sample, expect_hit in cases:
        hits = scan_text(sample, PATTERNS)
        got_hit = bool(hits)
        if got_hit != expect_hit:
            failures += 1
            print(f"SELFTEST-GAGAL {label}: expect={expect_hit} got={got_hit}")
    if failures:
        return 1
    print(f"SELFTEST-LULUS ({len(cases)} kasus)")
    return 0


def main(argv: list[str]) -> int:
    if "--selftest" in argv:
        return selftest()

    targets = [arg for arg in argv if not arg.startswith("--")]
    if not targets:
        print(__doc__)
        return 2

    patterns = PATTERNS + extra_patterns()
    files = collect_files(targets)
    if not files:
        print("PII-GATE: tidak ada berkas teks untuk diperiksa")
        return 1

    total_hits = 0
    for path in files:
        try:
            text = path.read_text(encoding="utf-8", errors="replace")
        except OSError as exc:
            print(f"GAGAL membaca {path}: {type(exc).__name__}")
            total_hits += 1
            continue
        for line_no, name in scan_text(text, patterns):
            print(f"GAGAL {path}:{line_no} pola={name}")
            total_hits += 1

    if total_hits:
        print(f"PII-GATE: GAGAL — {total_hits} temuan pada {len(files)} berkas (nilai tidak ditampilkan)")
        return 1
    print(f"PII-GATE: LULUS — {len(files)} berkas, 0 temuan")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
