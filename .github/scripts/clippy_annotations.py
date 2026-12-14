#!/usr/bin/env python3
"""Terjemahkan keluaran clippy/rustc menjadi anotasi GitHub Actions.

Dua bentuk ditangani:
1. Satu baris: `path/file.rs:BARIS:KOL: error|warning: pesan` (opsional ANSI).
2. Multi-baris rustc: baris `error[...]: pesan` diikuti baris `--> file:baris:kol`.

Baris lain diteruskan ke stdout apa adanya. Keluaran1 bila ada minimal
satu baris `error` (sehingga langkah CI tetap gagal).
"""

from __future__ import annotations

import re
import sys

SATU_BARIS = re.compile(
    r"^(?:\x1b\[[0-9;]*m)*"
    r"(?P<file>[^\s]+\.rs):(?P<baris>\d+):(?P<kol>\d+):\s+"
    r"(?P<level>error|warning)(?:\[[^\]]*\])?:\s+(?P<pesan>.*)$"
)
ARAH = re.compile(
    r"^(?:\s*-->\s+)(?P<file>[^\s:]+\.rs):(?P<baris>\d+):(?P<kol>\d+)"
)
AWAL_PESAN = re.compile(
    r"^(?:\x1b\[[0-9;]*m)*(?P<level>error|warning)(?:\[[^\]]*\])?:\s+(?P<pesan>.*)$"
)


def bersih(teks: str) -> str:
    return re.sub(r"\x1b\[[0-9;]*m", "", teks)


def anotasi(level: str, file: str, baris: str, kol: str, pesan: str) -> None:
    print(
        f"::{level} file={file},line={baris},col={kol},title={level}::{pesan}",
        flush=True,
    )


def main() -> int:
    ada_error = False
    tunda: tuple[str, str] | None = None  # (level, pesan) menunggu lokasi -->
    for baku in sys.stdin:
        baris = bersih(baku.rstrip("\n"))
        cocok = SATU_BARIS.match(baris)
        if cocok:
            level = cocok.group("level")
            if level == "error":
                ada_error = True
            anotasi(
                level,
                cocok.group("file"),
                cocok.group("baris"),
                cocok.group("kol"),
                cocok.group("pesan"),
            )
            continue
        arah = ARAH.match(baris)
        if arah and tunda:
            level, pesan = tunda
            if level == "error":
                ada_error = True
            anotasi(level, arah.group("file"), arah.group("baris"), arah.group("kol"), pesan)
            tunda = None
            continue
        awal = AWAL_PESAN.match(baris)
        if awal:
            tunda = (awal.group("level"), awal.group("pesan"))
            print(baris, flush=True)
            continue
        print(baris, flush=True)
    return 1 if ada_error else 0


if __name__ == "__main__":
    sys.exit(main())
