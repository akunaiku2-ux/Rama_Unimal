# Aturan R8 untuk UniFFI + JNA. Binding UniFFI memanggil Rust lewat pemetaan
# reflektif JNA, sehingga kelas binding dan anggota publik turunan JNA wajib
# dipertahankan. Diverifikasi lewat build release (R8) di CI.
-keep class uniffi.** { *; }
-keep class com.sun.jna.** { *; }
-keepclassmembers class * extends com.sun.jna.** { public *; }
-dontwarn java.awt.**
-dontwarn com.sun.awt.**
-dontwarn javax.swing.**
