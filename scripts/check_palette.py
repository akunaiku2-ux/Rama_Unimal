#!/usr/bin/env python3
"""Memeriksa kontras WCAG pasangan warna M3 pada palet di Color.kt.

Pemakaian: python3 scripts/check_palette.py
Keluaran: daftar pasangan yang gagal (kode keluar 1 bila ada). Tanpa dependensi.
"""

palettes = {
"Light": dict(primary="#0F6E62", onPrimary="#FFFFFF", primaryContainer="#A6F2E3", onPrimaryContainer="#00201C",
    secondary="#4A635F", onSecondary="#FFFFFF", secondaryContainer="#CCE8E2", onSecondaryContainer="#06201C",
    tertiary="#456179", onTertiary="#FFFFFF", tertiaryContainer="#CCE5FF", onTertiaryContainer="#001E31",
    error="#BA1A1A", onError="#FFFFFF", errorContainer="#FFDAD6", onErrorContainer="#410002",
    surface="#F5FBF8", onSurface="#171D1B", surfaceVariant="#DBE5E1", onSurfaceVariant="#3F4946",
    outline="#6F7976", outlineVariant="#BEC9C5", inverseSurface="#2C322F", inverseOnSurface="#EDF2EF", inversePrimary="#86D8C8",
    surfaceDim="#D5DBD8", surfaceBright="#F5FBF8", surfaceContainerLowest="#FFFFFF", surfaceContainerLow="#EFF5F2", surfaceContainer="#E9EFEC", surfaceContainerHigh="#E3E9E6", surfaceContainerHighest="#DEE4E1"),
"Dark": dict(primary="#86D8C8", onPrimary="#003730", primaryContainer="#005047", onPrimaryContainer="#A6F2E3",
    secondary="#B1CCC6", onSecondary="#1C3531", secondaryContainer="#334B47", onSecondaryContainer="#CCE8E2",
    tertiary="#ADC9E6", onTertiary="#153349", tertiaryContainer="#2D4961", onTertiaryContainer="#CCE5FF",
    error="#FFB4AB", onError="#690005", errorContainer="#93000A", onErrorContainer="#FFDAD6",
    surface="#0F1513", onSurface="#DEE4E1", surfaceVariant="#3F4946", onSurfaceVariant="#BEC9C5",
    outline="#89938F", outlineVariant="#3F4946", inverseSurface="#DEE4E1", inverseOnSurface="#2C322F", inversePrimary="#0F6E62",
    surfaceDim="#0F1513", surfaceBright="#353B38", surfaceContainerLowest="#0A100E", surfaceContainerLow="#171D1B", surfaceContainer="#1B211F", surfaceContainerHigh="#252C29", surfaceContainerHighest="#303734"),
"Dusk": dict(primary="#D9C58A", onPrimary="#392E00", primaryContainer="#554400", onPrimaryContainer="#F6E3A6",
    secondary="#D3C5A2", onSecondary="#372F1B", secondaryContainer="#4E452F", onSecondaryContainer="#F1E1BE",
    tertiary="#A9CFD0", onTertiary="#073738", tertiaryContainer="#244E4F", onTertiaryContainer="#C4EBEC",
    error="#FFB4AB", onError="#690005", errorContainer="#93000A", onErrorContainer="#FFDAD6",
    surface="#16140E", onSurface="#E8E2D4", surfaceVariant="#4C4639", onSurfaceVariant="#CFC6B3",
    outline="#98907E", outlineVariant="#4C4639", inverseSurface="#E8E2D4", inverseOnSurface="#2C2A22", inversePrimary="#6D5900",
    surfaceDim="#16140E", surfaceBright="#3C3931", surfaceContainerLowest="#100E09", surfaceContainerLow="#1E1C15", surfaceContainer="#222018", surfaceContainerHigh="#2C2A22", surfaceContainerHighest="#38352C"),
"Oled": dict(primary="#86D8C8", onPrimary="#003730", primaryContainer="#005047", onPrimaryContainer="#A6F2E3",
    secondary="#B1CCC6", onSecondary="#1C3531", secondaryContainer="#334B47", onSecondaryContainer="#CCE8E2",
    tertiary="#ADC9E6", onTertiary="#153349", tertiaryContainer="#2D4961", onTertiaryContainer="#CCE5FF",
    error="#FFB4AB", onError="#690005", errorContainer="#93000A", onErrorContainer="#FFDAD6",
    surface="#000000", onSurface="#DEE4E1", surfaceVariant="#3F4946", onSurfaceVariant="#BEC9C5",
    outline="#89938F", outlineVariant="#3F4946", inverseSurface="#DEE4E1", inverseOnSurface="#2C322F", inversePrimary="#0F6E62",
    surfaceDim="#000000", surfaceBright="#2A302E", surfaceContainerLowest="#000000", surfaceContainerLow="#050A08", surfaceContainer="#0B100F", surfaceContainerHigh="#151A19", surfaceContainerHighest="#202523"),
}
# Palet harus identik dengan Color.kt (core-designsystem). Jika Color.kt berubah,
# perbarui tabel di sini lalu jalankan: python3 scripts/check_palette.py
def lum(h):
    h=h.lstrip('#'); r,g,b=[int(h[i:i+2],16)/255 for i in (0,2,4)]
    f=lambda c: c/12.92 if c<=0.03928 else ((c+0.055)/1.055)**2.4
    return 0.2126*f(r)+0.7152*f(g)+0.0722*f(b)
def cr(a,b):
    la,lb=lum(a),lum(b); hi,lo=max(la,lb),min(la,lb); return (hi+0.05)/(lo+0.05)
pairs=[("onPrimary","primary",4.5),("onPrimaryContainer","primaryContainer",4.5),("onSecondary","secondary",4.5),("onSecondaryContainer","secondaryContainer",4.5),("onTertiary","tertiary",4.5),("onTertiaryContainer","tertiaryContainer",4.5),("onError","error",4.5),("onErrorContainer","errorContainer",4.5),("onSurface","surface",4.5),("onSurface","surfaceContainerHighest",4.5),("onSurface","surfaceContainerLow",4.5),("onSurface","surfaceContainerHigh",4.5),("onSurfaceVariant","surfaceVariant",4.5),("onSurfaceVariant","surface",4.5),("outline","surface",3.0),("primary","surface",3.0),("primary","surfaceContainerHighest",3.0),("error","surface",3.0),("inverseOnSurface","inverseSurface",4.5),("primary","surfaceContainer",3.0),("onSurface","surfaceBright",4.5)]
for name,p in palettes.items():
    bad=[]
    for a,b,need in pairs:
        v=cr(p[a],p[b])
        if v<need: bad.append(f"{a}/{b}={v:.2f}<{need}")
    print(name, "OK" if not bad else "FAIL "+"; ".join(bad))

bad_total=0
for name,p in palettes.items():
    bad=[]
    for a,b,need in pairs:
        v=cr(p[a],p[b])
        if v<need: bad.append(f"{a}/{b}={v:.2f}<{need}")
    bad_total+=len(bad)
    print(f"{name}: " + ("OK" if not bad else "GAGAL "+"; ".join(bad)))
raise SystemExit(1 if bad_total else 0)
