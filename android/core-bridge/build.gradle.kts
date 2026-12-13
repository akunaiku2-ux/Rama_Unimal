// Binding Kotlin hasil generate UniFFI ditulis ke build/generated/uniffi/kotlin
// oleh CI (atau scripts/gen-uniffi.sh secara lokal) dan didaftarkan sebagai
// direktori sumber statis lewat Variant API.
plugins {
    alias(libs.plugins.android.library)
}

android {
    namespace = "app.ramaunimal.core.bridge"
    compileSdk = 37
    // Compose 1.13.1 mensyaratkan API 37.1+ (lihat ci.yml: platforms;android-37.1).
    compileSdkMinor = 1

    defaultConfig {
        minSdk = 26
        // WAJIB: file consumer-rules.pro TIDAK digabung otomatis oleh AGP.
        // Tanpa deklarasi ini aturan keep uniffi/jna inert → R8 membuangnya
        // dan panggilan FFI pertama force-close (v0.1.0, D-029).
        consumerProguardFiles("consumer-rules.pro")
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

val uniffiGeneratedDir = layout.buildDirectory.dir("generated/uniffi/kotlin")

androidComponents {
    onVariants { variant ->
        variant.sources.kotlin?.addStaticSourceDirectory(uniffiGeneratedDir.get().asFile.absolutePath)
    }
}

dependencies {
    implementation(libs.kotlinx.coroutines.core)
    // UniFFI memanggil Rust lewat JNA; artefak @aar membawa libjnidispatch.so.
    implementation("net.java.dev.jna:jna:${libs.versions.jna.get()}@aar")
}
