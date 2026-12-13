# Aturan R8 untuk UniFFI + JNA. Binding UniFFI memanggil Rust lewat pemetaan
# reflektif JNA, sehingga kelas binding dan anggota publik turunan JNA wajib
# dipertahankan.
# Status F8/F9: keberadaan kelas penanda `uniffi.rama.UniffiLib` +
# `com.sun.jna.Native/Function/JNIEnv` pada dex release diverifikasi otomatis
# oleh `apk_verify.py --variant release` [HASIL-CI] (kelas penanda sejak
# D-029 — pemeriksaan "ada apa saja" terlalu longgar). File ini HANYA aktif
# bila di-wire `consumerProguardFiles("consumer-rules.pro")` — pada v0.1.0
# belum terpasang sehingga R8 membuang JNA (force close), lihat D-029.
-keep class uniffi.** { *; }
-keep class com.sun.jna.** { *; }
-keepclassmembers class * extends com.sun.jna.** { public *; }
-dontwarn java.awt.**
-dontwarn com.sun.awt.**
-dontwarn javax.swing.**
