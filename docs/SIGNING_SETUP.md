# Penyiapan kunci penanda tangan rilis

APK Android harus ditandai dengan kunci yang **sama selamanya** agar pembaruan
aplikasi dapat dipasang menimpa versi sebelumnya. Kunci itu dibuat dan disimpan
oleh **pemilik repo**, bukan oleh agen dan tidak pernah masuk ke Git.

## Keadaan saat ini

| Keadaan | Akibat |
| --- | --- |
| Secret penanda tangan belum tersedia | `release.yml` menandatangani APK dengan kunci sementara yang dibuat di dalam runner. Aset diberi label `TIDAK-UNTUK-PEMBARUAN`. |
| Secret penanda tangan sudah tersedia | `release.yml` memakai keystore pemilik. APK dapat dipasang menimpa versi rilis sebelumnya. |

Status terkini: lihat [STATUS.md](STATUS.md).

## Langkah 1 — buat keystore (sekali, di komputer pemilik)

Butuh `keytool` (bagian dari JDK). Ganti nilai dalam kurung siku.

```bash
keytool -genkeypair -v \
  -keystore rama-unimal-release.jks \
  -alias rama-unimal \
  -keyalg RSA -keysize 4096 -sigalg SHA256withRSA \
  -validity 10950
```

`-validity 10950` berarti 30 tahun. Simpan keystore dan kata sandinya di
pengelola kata sandi. **Kehilangan keystore berarti tidak mungkin lagi menerbitkan
pembaruan** dengan tanda tangan yang sama.

Catat sidik jari sertifikat untuk dokumentasi:

```bash
keytool -list -v -keystore rama-unimal-release.jks | grep -E "SHA256:|SHA-256:"
```

## Langkah 2 — ubah keystore menjadi base64

Linux:

```bash
base64 -w 0 rama-unimal-release.jks > rama-unimal-release.b64
```

macOS:

```bash
base64 -i rama-unimal-release.jks -o rama-unimal-release.b64
```

Jangan unggah berkas `*.b64` ke mana pun; isinya adalah keystore itu sendiri.

## Langkah 3 — tambahkan secret ke repo

Pengaturan repo → *Actions* → *Secrets and variables* → *Actions* → *New repository
secret*. Tambahkan empat secret:

| Nama secret | Nilai |
| --- | --- |
| `ANDROID_KEYSTORE_B64` | isi berkas `rama-unimal-release.b64` (satu baris) |
| `ANDROID_KEYSTORE_PASSWORD` | kata sandi keystore |
| `ANDROID_KEY_ALIAS` | `rama-unimal` |
| `ANDROID_KEY_PASSWORD` | kata sandi kunci (sama dengan kata sandi keystore bila tidak diubah saat pembuatan) |

Agar lebih aman, letakkan keempatnya sebagai *environment secrets* pada sebuah
environment (mis. `release`) dengan *required reviewer* pemilik, lalu rujuk
environment itu dari `release.yml`.

## Langkah 4 — periksa hasilnya

Setelah secret tersedia, terbitkan tag `vX.Y.Z`. Di halaman rilis GitHub:

1. Unduh APK dan `SHA256SUMS`.
2. Cocokkan `sha256sum <apk>` dengan berkas checksum.
3. Periksa sertifikat penanda tangan:

   ```bash
   apksigner verify --print-certs <apk>
   ```

   Sidik jari `SHA-256` harus sama dengan yang dicatat di Langkah 1.

## Catatan tentang APK debug dari CI

APK debug dari CI ditandai dengan kunci debug bawaan runner yang **berbeda di
setiap run**. Karena itu:

- APK debug hanya untuk pengujian.
- Sebelum memasang APK debug baru, copot pemasangan APK debug lama
  (`adb uninstall app.ramaunimal.mobile`).
- Jangan gunakan APK debug sebagai dasar pembaruan jangka panjang.
