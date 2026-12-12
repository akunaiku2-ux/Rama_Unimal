# Aturan R8 untuk UniFFI + JNA. Binding UniFFI memanggil Rust lewat pemetaan
# reflektif JNA, sehingga kelas binding dan anggota publik turunan JNA wajib
# dipertahankan.
# Status: [HIPOTESIS] — aturan ini belum diuji; build release (R8) pertama baru
# berjalan pada F8 dan hasilnya dicatat di docs/PERFORMANCE.md.
-keep class uniffi.** { *; }
-keep class com.sun.jna.** { *; }
-keepclassmembers class * extends com.sun.jna.** { public *; }
-dontwarn java.awt.**
-dontwarn com.sun.awt.**
-dontwarn javax.swing.**
