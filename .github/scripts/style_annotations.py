#!/usr/bin/env python3
"""Terjemahkan keluaran alat gaya Kotlin (ktlint/detekt) menjadi anotasi.

Pola yang ditangkap: `path/file.kt:BARIS:KOL: pesan` (ktlint) dan varian
`... [rule-id]` (detekt text reporter). Tanpa kata `error|warning` di
baris — semuanya dilaporkan sebagai ::warning (tahap laporan, D-040).
Baris lain diteruskan ke stdout; keluaran1 bila ada temuan.
"""

from __future__ import annotations

import re
import sys

POLA = re.compile(
    r"^(?P<file>[^\s]+\.kt):(?P<baris>\d+):(?P<kol>\d+):\s*(?P<pesan>.+)$"
)


def main() -> int:
    ada = False
    for baku in sys.stdin:
        baris = re.sub(r"\x1b\[[0-9;]*m", "", baku.rstrip("\n"))
        cocok = POLA.match(baris)
        if cocok:
            ada = True
            print(
                f"::warning file={cocok.group('file')},"
                f"line={cocok.group('baris')},"
                f"col={cocok.group('kol')},"
                f"title=ktlint/detekt::{cocok.group('pesan')}",
                flush=True,
            )
        else:
            print(baris, flush=True)
    return 1 if ada else 0


if __name__ == "__main__":
    sys.exit(main())
