import java.util.Properties

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.compose)
}

// Versi diturunkan dari tag rilis (vX.Y.Z) oleh CI. Nilai default dipakai untuk
// build lokal agar tetap dapat dipasang berdampingan.
val versionNameFromEnv: String? = System.getenv("RAMA_VERSION_NAME")
val versionCodeFromEnv: Int? = System.getenv("RAMA_VERSION_CODE")?.toIntOrNull()

android {
    namespace = "app.ramaunimal.mobile"
    compileSdk = 37
    // Compose 1.13.1 mensyaratkan API 37.1+ (lihat ci.yml: platforms;android-37.1).
    compileSdkMinor = 1
    // Harus sama dengan paket `ndk;...` yang dipasang di CI (lihat ci.yml).
    ndkVersion = "28.2.13676358"

    defaultConfig {
        applicationId = "app.ramaunimal.mobile"
        minSdk = 26
        targetSdk = 37
        versionCode = versionCodeFromEnv ?: 1
        versionName = versionNameFromEnv ?: "0.0.0-dev"
    }

    // Satu APK per ABI (arm64-v8a, armeabi-v7a); x86_64 tidak pernah dirilis.
    splits {
        abi {
            isEnable = true
            reset()
            include("arm64-v8a", "armeabi-v7a")
            isUniversalApk = false
        }
    }

    // Tanda tangan build rilis lewat env: diisi CI biasa dengan kunci sementara
    // per run (F8) atau release.yml dengan keystore pemilik dari secret repo (F9,
    // SIGNING_SETUP.md). Tanpa env ini (build lokal), APK rilis tetap unsigned.
    val ciKeystorePath: String? = System.getenv("RAMA_CI_KEYSTORE")
    if (ciKeystorePath != null) {
        signingConfigs.create("ci") {
            storeFile = file(ciKeystorePath)
            storePassword = System.getenv("RAMA_CI_KEYSTORE_PASSWORD")
            keyAlias = System.getenv("RAMA_CI_KEY_ALIAS") ?: "rama-ci"
            keyPassword = System.getenv("RAMA_CI_KEY_PASSWORD")
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(getDefaultProguardFile("proguard-android-optimize.txt"), "proguard-rules.pro")
            if (ciKeystorePath != null) {
                signingConfig = signingConfigs.getByName("ci")
            }
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    buildFeatures {
        compose = true
        buildConfig = true
    }
}

kotlin {
    compilerOptions {
        // API Material 3 Expressive yang dipakai UI masih eksperimental pada material3 1.5.0.
        optIn.addAll(
            "androidx.compose.material3.ExperimentalMaterial3Api",
            "androidx.compose.material3.ExperimentalMaterial3ExpressiveApi",
        )
    }
}

dependencies {
    implementation(project(":core-bridge"))
    implementation(project(":core-designsystem"))

    implementation(libs.androidx.core.ktx)
    implementation(libs.androidx.core.splashscreen)
    implementation(libs.androidx.activity.compose)
    implementation(libs.androidx.lifecycle.runtime.compose)
    implementation(libs.androidx.lifecycle.viewmodel.compose)
    implementation(libs.kotlinx.coroutines.core)

    testImplementation(libs.junit)
}
