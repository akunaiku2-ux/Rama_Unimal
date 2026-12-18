#!/usr/bin/env python3
"""Validasi tag SemVer dan pemetaan versionCode Android tanpa overflow."""

from __future__ import annotations

import re
import sys

MAX_ANDROID_VERSION_CODE = 2_147_483_647
TAG_PATTERN = re.compile(r"v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)")


def parse_tag(tag: str) -> tuple[str, int]:
    match = TAG_PATTERN.fullmatch(tag)
    if match is None:
        raise ValueError("tag harus berformat SemVer vX.Y.Z tanpa nol awal")

    major, minor, patch = (int(part) for part in match.groups())
    if minor > 99 or patch > 99:
        raise ValueError("komponen minor dan patch harus 0..99 untuk pemetaan versionCode")
    code = major * 10_000 + minor * 100 + patch
    if code < 1 or code > MAX_ANDROID_VERSION_CODE:
        raise ValueError("versionCode harus berada pada rentang 1..2.147.483.647")
    return tag[1:], code


def selftest() -> int:
    valid = {
        "v0.1.0": ("0.1.0", 100),
        "v1.2.3": ("1.2.3", 10_203),
        "v214748.36.47": ("214748.36.47", 2_147_483_647),
    }
    invalid = (
        "v0.0.0",
        "v1.100.0",
        "v1.0.100",
        "v214749.0.0",
        "v01.2.3",
        "v1.02.3",
        "1.2.3",
        "v1.2",
        "v1.2.3-rc.1",
    )
    for tag, expected in valid.items():
        if parse_tag(tag) != expected:
            print(f"SELFTEST-GAGAL: {tag}", file=sys.stderr)
            return 1
    for tag in invalid:
        try:
            parse_tag(tag)
        except ValueError:
            continue
        print(f"SELFTEST-GAGAL: tag tidak valid diterima: {tag}", file=sys.stderr)
        return 1
    print(f"SELFTEST-LULUS ({len(valid) + len(invalid)} kasus)")
    return 0


def main(argv: list[str]) -> int:
    if argv == ["--selftest"]:
        return selftest()
    if len(argv) != 1:
        print("pemakaian: version_code.py <tag-vX.Y.Z> | --selftest", file=sys.stderr)
        return 2
    try:
        name, code = parse_tag(argv[0])
    except ValueError as exc:
        print(f"Tag rilis ditolak: {exc}", file=sys.stderr)
        return 1
    print(f"name={name}")
    print(f"code={code}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
