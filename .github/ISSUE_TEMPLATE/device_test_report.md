---
name: Laporan uji perangkat
about: Laporkan hasil uji di HP nyata (lihat docs/DEVICE_TEST_PLAN.md)
labels: ["device-test"]
---

## Perangkat

- Tipe HP:
- Versi Android:
- RAM:
- ABI (arm64-v8a / armeabi-v7a):

## Versi aplikasi

- Versi:
- SHA-256 APK:

## Skenario yang diuji

| Skenario | Hasil | Catatan |
| --- | --- | --- |
| Pemasangan dan pembukaan pertama | | |
| Beranda memuat data nyata | | |
| Pencarian dan penjelajahan | | |
| Pembaca PDF: kecil / besar / rusak / terproteksi | | |
| Zoom, pan, lompat halaman, mode malam | | |
| Unduhan, jeda, dan lanjutkan | | |
| Mode pesawat / jaringan lambat | | |
| Rotasi dan layar besar | | |

## Keluaran diagnostik (opsional)

```
adb shell dumpsys meminfo app.ramaunimal.mobile
adb shell dumpsys gfxinfo app.ramaunimal.mobile
```

<!-- Jangan menyertakan kredensial, cookie, atau data pribadi. -->
