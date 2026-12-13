# Aturan R8 untuk UniFFI + JNA. Binding UniFFI memanggil Rust lewat pemetaan
# reflektif JNA, sehingga kelas binding dan anggota publik turunan JNA wajib
# dipertahankan.
# Status F8: keberadaan kelas `uniffi.**` + `com.sun.jna.**` pada dex release
# diverifikasi otomatis oleh `apk_verify.py --variant release` [HASIL-CI];
# pemuatan binding pada runtime tetap [HIPOTESIS] sampai uji perangkat
# (angka ukuran di docs/PERFORMANCE.md).
-keep class uniffi.** { *; }
-keep class com.sun.jna.** { *; }
-keepclassmembers class * extends com.sun.jna.** { public *; }
-dontwarn java.awt.**
-dontwarn com.sun.awt.**
-dontwarn javax.swing.**
