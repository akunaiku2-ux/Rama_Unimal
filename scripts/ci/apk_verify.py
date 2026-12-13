#!/usr/bin/env python3
"""Memverifikasi APK hasil build: ABI, zipalign 16 KB, tanda tangan, ukuran, dan
pemindaian konten terlarang.

Pemakaian:
  python3 scripts/ci/apk_verify.py --apk-dir <dir> --report <file.md> \
      --variant debug|release [--budget-mb 15]

Keluaran hanya berisi nama berkas, ukuran, dan hasil pemeriksaan (lulus/gagal).
Nilai rahasia untuk pemindaian (opsional) dibaca dari env `APK_SCAN_FORBIDDEN`
(satu nilai per baris) dan tidak pernah dicetak.
"""

from __future__ import annotations

import argparse
import base64
import hashlib
import os
import re
import subprocess
import sys
import urllib.parse
import zipfile
from pathlib import Path

ALLOWED_ABIS = {"arm64-v8a", "armeabi-v7a"}
# Rujukan yang dikecualikan per label: hanya boleh berasal dari kelas-kelas ini.
# `androidx.core` (wajib ada di setiap aplikasi) memuat LinkifyCompat yang
# mengimpor android.webkit.WebView; kelas itu tidak ada pada APK release
# hasil R8 (diverifikasi di F8). Pengecualian HANYA untuk `--variant debug`;
# release memakai himpunan kosong — ketat penuh (D-013). Rujukan lain tetap gagal.
ALLOWED_REFERRERS = {
    "kelas WebView": frozenset({"Landroidx/core/text/util/LinkifyCompat;"}),
}

FORBIDDEN_PATTERNS = {
    "kunci pribadi": re.compile(rb"-----BEGIN (RSA |EC |OPENSSH |DSA |PGP )?PRIVATE KEY-----"),
    "token GitHub": re.compile(rb"\bgh[pousr]_[A-Za-z0-9]{36}\b|\bgithub_pat_[A-Za-z0-9_]{22,}\b"),
    "kunci AWS": re.compile(rb"\bAKIA[0-9A-Z]{16}\b"),
    "kelas WebView": re.compile(rb"Landroid/webkit/WebView(?:Client)?;"),
}


def run(cmd: list[str]) -> tuple[int, str]:
    proc = subprocess.run(cmd, capture_output=True, text=True)
    return proc.returncode, proc.stdout + proc.stderr


def sha256_of(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b""):
            digest.update(chunk)
    return digest.hexdigest()


def forbidden_values() -> list[bytes]:
    raw = os.environ.get("APK_SCAN_FORBIDDEN", "")
    return [line.strip().encode("utf-8") for line in raw.splitlines() if line.strip()]


def dex_referrers(dex: bytes, pattern: re.Pattern[bytes], build_tools: Path) -> list[str]:
    """Semua kelas di dalam dex yang merujuk pola terlarang (lewat dexdump)."""
    dexdump = build_tools / "dexdump"
    if not dexdump.is_file():
        return ""
    import tempfile

    with tempfile.NamedTemporaryFile(suffix=".dex", delete=False) as handle:
        handle.write(dex)
        tmp = handle.name
    try:
        proc = subprocess.run(
            [str(dexdump), "-d", tmp], capture_output=True, text=True, errors="replace"
        )
    finally:
        os.unlink(tmp)
    if proc.returncode != 0:
        return ""
    try:
        text_pattern = re.compile(pattern.pattern.decode("ascii"))
    except UnicodeDecodeError:
        return ""
    current = ""
    found: list[str] = []
    for line in proc.stdout.splitlines():
        stripped = line.strip()
        if stripped.startswith("Class descriptor"):
            current = stripped.split("'")[1] if "'" in stripped else stripped
        elif current and text_pattern.search(line) and current not in found:
            found.append(current)
    return found


def scan_entries(
    apk: zipfile.ZipFile,
    secrets: list[bytes],
    build_tools: Path,
    allowed_referrers: dict[str, frozenset[str]],
) -> tuple[dict[str, str], dict[str, str]]:
    """Mengembalikan (temuan gagal, catatan yang dikecualikan)."""
    findings: dict[str, str] = {}
    notes: dict[str, str] = {}
    referrers_by_label: dict[str, set[str]] = {}
    matched_at: dict[str, str] = {}
    for info in apk.infolist():
        if info.is_dir():
            continue
        name = info.filename
        data = apk.read(info)
        for label, pattern in FORBIDDEN_PATTERNS.items():
            if pattern.search(data):
                matched_at.setdefault(label, name)
                if name.endswith(".dex"):
                    referrers_by_label.setdefault(label, set()).update(
                        dex_referrers(data, pattern, build_tools)
                    )
        for index, secret in enumerate(secrets, start=1):
            variants = {
                secret,
                secret.lower(),
                secret.upper(),
                secret.hex().encode("ascii"),
            }
            variants.add(base64.b64encode(secret))
            variants.add(urllib.parse.quote_plus(secret.decode("utf-8", "replace")).encode("ascii"))
            if any(variant and variant in data for variant in variants):
                findings.setdefault(f"nilai rahasia #{index}", f"ditemukan di {name}")

    for label, at in matched_at.items():
        referrers = referrers_by_label.get(label, set())
        allowed = allowed_referrers.get(label, frozenset())
        if referrers and referrers <= allowed:
            notes[label] = (
                f"hanya dirujuk {', '.join(sorted(referrers))} (rujukan wajib "
                "androidx.core; APK release diverifikasi terpisah)"
            )
        else:
            detail = f"ditemukan di {at}"
            if referrers:
                detail += " — dirujuk oleh " + "; ".join(sorted(referrers))
            else:
                detail += " — penelusuran kelas tidak tersedia"
            findings.setdefault(label, detail)
    return findings, notes


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--apk-dir", required=True)
    parser.add_argument("--report", required=True)
    parser.add_argument("--variant", choices=["debug", "release"], required=True)
    parser.add_argument("--budget-mb", type=float, default=15.0)
    parser.add_argument("--build-tools", default=os.environ.get("ANDROID_BUILD_TOOLS", ""))
    args = parser.parse_args()

    build_tools = Path(args.build_tools)
    zipalign = build_tools / "zipalign"
    apksigner = build_tools / "apksigner"
    budget = int(args.budget_mb * 1024 * 1024)
    secrets = forbidden_values()
    # D-013: pengecualian LinkifyCompat hanya untuk debug; release ketat penuh.
    allowed = ALLOWED_REFERRERS if args.variant == "debug" else {}
    apks = sorted(Path(args.apk_dir).glob("*.apk"))
    if not apks:
        print(f"Tidak ada APK di {args.apk_dir}", file=sys.stderr)
        return 2

    rows: list[str] = []
    ok = True
    for apk in apks:
        checks: list[tuple[str, bool, str]] = []
        with zipfile.ZipFile(apk) as archive:
            entries = archive.namelist()
            abis = sorted({e.split("/")[1] for e in entries if e.startswith("lib/") and e.count("/") >= 2})
            checks.append(("hanya ABI yang diizinkan", set(abis) <= ALLOWED_ABIS and bool(abis), ", ".join(abis)))
            expected = next((abi for abi in ALLOWED_ABIS if f"-{abi}-" in apk.name), None)
            if expected:
                checks.append((f"APK {expected} hanya memuat {expected}", abis == [expected], ", ".join(abis)))
            findings, notes = scan_entries(archive, secrets, build_tools, allowed)
            scan_detail = (
                "; ".join(f"{k}: {v}" for k, v in findings.items())
                or "; ".join(f"catatan {k}: {v}" for k, v in notes.items())
                or "bersih"
            )
            checks.append(("pemindaian konten terlarang", not findings, scan_detail))

            if args.variant == "release":
                # D-012/D-029: keep-rule diverifikasi dengan KELAS PENANDA —
                # kelas yang pernah terbuang karena consumer-rules.pro tak
                # terpasang (v0.1.0). Pemeriksaan "ada uniffi/jna apa saja"
                # terbukti terlalu longgar.
                dex_blobs = [archive.read(n) for n in entries if n.endswith(".dex")]
                sentinels = (
                    b"Luniffi/rama/UniffiLib;",
                    b"Lcom/sun/jna/Native;",
                    b"Lcom/sun/jna/Function;",
                    b"Lcom/sun/jna/JNIEnv;",
                )
                missing = [
                    s.decode() for s in sentinels if not any(s in blob for blob in dex_blobs)
                ]
                checks.append(
                    (
                        "kelas penanda uniffi/jna bertahan R8",
                        not missing,
                        "semua ada" if not missing else "HILANG: " + ", ".join(missing),
                    )
                )

        code, out = run([str(zipalign), "-c", "-P", "16", "-v", "4", str(apk)])
        checks.append(("zipalign -c -P 16 (penyelarasan halaman 16 KB)", code == 0, ""))

        code, out = run([str(apksigner), "verify", "--verbose", str(apk)])
        verified = "Verifies" in out and code == 0
        checks.append(("apksigner verify", verified, ""))

        size = apk.stat().st_size
        if args.variant == "release":
            checks.append(
                (f"ukuran < anggaran {args.budget_mb:g} MB (batas keras)", size < budget, f"{size / 1024 / 1024:.2f} MB")
            )
        else:
            checks.append(("ukuran (debug, diukur saja)", True, f"{size / 1024 / 1024:.2f} MB"))

        failed = [name for name, passed, _ in checks if not passed]
        ok = ok and not failed
        rows.append(f"### {apk.name}")
        rows.append("")
        rows.append(f"- SHA-256: `{sha256_of(apk)}`")
        rows.append(f"- Ukuran: {size / 1024 / 1024:.2f} MB ({size} byte)")
        for name, passed, detail in checks:
            rows.append(f"- {'lulus' if passed else 'GAGAL'} — {name}" + (f" ({detail})" if detail else ""))
        rows.append("")

    header = [
        f"# Verifikasi APK ({args.variant})",
        "",
        f"Jumlah APK: {len(apks)}. Kesimpulan: {'LULUS' if ok else 'GAGAL'}.",
        "",
    ]
    Path(args.report).write_text("\n".join(header + rows) + "\n", encoding="utf-8")
    print("\n".join(header + rows))
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
