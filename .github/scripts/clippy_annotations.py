#!/usr/bin/env python3
"""Terjemahkan keluaran clippy/rustc menjadi anotasi GitHub Actions.

Baris berpola `path/file.rs:BARIS:KOL: pesan` (opsional ANSI dan kode
lint `error[clippy::x]:`) menjadi ::error/::warning — anotasi inilah yang
dapat dibaca lewat API check-runs oleh klien yang memblokir log blob.
Baris lain diteruskan ke stdout apa adanya.
"""

from __future__ import annotations

import re
import sys

POLA = re.compile(
    r"^(?P<ansi>\x1b\[[0-9;]*m)*"
    r"(?P<file>[^\s]+\.rs):(?P<baris>\d+):(?P<kol>\d+):\s+"
    r"(?P<level>error|warning)(?P<kode>\[[^\]]*\])?:\s+(?P<pesan>.*)$"
)


def bersih(teks: str) -> str:
    return re.sub(r"\x1b\[[0-9;]*m", "", teks)


def main() -> int:
    kode_keluar = 0
    for baku in sys.stdin:
        baris = bersih(baku.rstrip("\n"))
        cocok = POLA.match(baris)
        if cocok:
            level = "error" if cocok.group("level") == "error" else "warning"
            pesan = cocok.group("pesan")
            kode = (cocok.group("kode") or "").strip("[]")
            if level == "error":
                kode_keluar = 1
            print(
                f"::{level} file={cocok.group('file')},"
                f"line={cocok.group('baris')},"
                f"col={cocok.group('kol')},"
                f"title={kode or level}::{pesan}",
                flush=True,
            )
        else:
            print(baris, flush=True)
    return kode_keluar


if __name__ == "__main__":
    sys.exit(main())
