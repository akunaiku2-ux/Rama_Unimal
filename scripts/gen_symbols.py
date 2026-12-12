#!/usr/bin/env python3
"""Menghasilkan registri ikon vektor khusus (Sym.*) dari Material Symbols Rounded.

Sumber: https://github.com/google/material-design-icons (Apache-2.0). Hanya data
path SVG yang diambil; berkas Kotlin ditulis ulang oleh generator ini sehingga
aplikasi TIDAK perlu dependensi material-icons-extended.

Pemakaian (butuh `gh` terautentikasi untuk membaca repo publik):
    python3 scripts/gen_symbols.py symbols.txt out/Symbols.kt

Format symbols.txt: satu nama per baris, mis. `home` (outlined) atau `home!`
(outlined + varian terisi `*Filled`).
"""

from __future__ import annotations

import argparse
import base64
import json
import re
import subprocess
import sys
import xml.etree.ElementTree as ET

REPO = "google/material-design-icons"
BASE = "symbols/web/{name}/materialsymbolsrounded"
SVG_NS = "{http://www.w3.org/2000/svg}"


def fetch(path: str) -> str:
    out = subprocess.run(
        ["gh", "api", f"repos/{REPO}/contents/{path}?ref=master"],
        check=True,
        capture_output=True,
        text=True,
    ).stdout
    return base64.b64decode(json.loads(out)["content"]).decode("utf-8")


def pascal(name: str) -> str:
    return "".join(part.capitalize() for part in re.split(r"[_\-\s]+", name) if part)


def paths_of(svg: str) -> list[str]:
    root = ET.fromstring(svg)
    tag_path = SVG_NS + "path"
    result = [el.attrib["d"].strip() for el in root.iter(tag_path) if el.attrib.get("d")]
    return result


def kotlin_string(value: str) -> str:
    return '"' + value.replace("\\", "\\\\").replace('"', '\\"') + '"'


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("symbols", help="berkas daftar nama simbol")
    parser.add_argument("out", help="berkas Kotlin keluaran")
    args = parser.parse_args()

    names = [
        line.strip()
        for line in open(args.symbols, encoding="utf-8").read().splitlines()
        if line.strip() and not line.startswith("#")
    ]

    props: list[str] = []
    for entry in names:
        base = entry[:-1] if entry.endswith("!") else entry
        props.append(pascal(base))
        if entry.endswith("!"):
            props.append(pascal(base) + "Filled")
    dups = sorted({name for name in props if props.count(name) > 1})
    if dups:
        print(f"nama properti kembar: {', '.join(dups)}", file=sys.stderr)
        return 1

    blocks: list[str] = []
    for entry in names:
        filled = entry.endswith("!")
        name = entry[:-1] if filled else entry
        outlined = paths_of(fetch(BASE.format(name=name) + f"/{name}_24px.svg"))
        blocks.append(
            render(pascal(name), outlined)
        )
        if filled:
            solid = paths_of(fetch(BASE.format(name=name) + f"/{name}_fill1_24px.svg"))
            blocks.append(render(pascal(name) + "Filled", solid))

    header = '''// DIBANGKITKAN oleh scripts/gen_symbols.py dari Material Symbols Rounded.
// Sumber: github.com/google/material-design-icons, lisensi Apache-2.0.
// Jangan sunting manual: ubah daftar simbol lalu jalankan ulang generator.

package app.ramaunimal.core.designsystem.icon

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.addPathNodes
import androidx.compose.ui.graphics.vector.group
import androidx.compose.ui.unit.dp

/** Registri ikon vektor khusus (varian outline) yang ditulis dari Material Symbols Rounded. */
object Sym {
'''
    footer = '''}

private fun vector(name: String, blocks: ImageVector.Builder.() -> Unit): ImageVector =
    ImageVector.Builder(
        name = name,
        defaultWidth = 24.dp,
        defaultHeight = 24.dp,
        viewportWidth = 960f,
        viewportHeight = 960f,
    )
        .apply(blocks)
        .build()
'''
    body = "\n\n".join(
        "\n".join("    " + line for line in block.splitlines()) for block in blocks
    )
    with open(args.out, "w", encoding="utf-8") as handle:
        handle.write(header + body + "\n" + footer)
    print(f"wrote {args.out}: {len(blocks)} ikon")
    return 0


def render(prop: str, paths: list[str]) -> str:
    """Satu properti `val Nama: ImageVector by lazy { ... }` tanpa indentasi awal."""
    lines = [
        f"/** Simbol `{prop}` (Material Symbols Rounded). */",
        f"val {prop}: ImageVector by lazy {{",
        f"    vector(\"Rounded.{prop}\") {{",
        "        group(translationY = 960f) {",
    ]
    for index, d in enumerate(paths):
        name = f"                    name = {kotlin_string(f'{prop}{index}')},\n" if len(paths) > 1 else ""
        lines += [
            "            addPath(",
            f"                pathData = addPathNodes({kotlin_string(d)}),",
            name.rstrip("\n") if name else None,
            "                fill = SolidColor(Color.Black),",
            "            )",
        ]
        lines = [line for line in lines if line is not None]
    lines += [
        "        }",
        "    }",
        "}",
    ]
    return "\n".join(lines)


if __name__ == "__main__":
    sys.exit(main())
