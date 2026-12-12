// Plugin tingkat atas. AGP 9 memakai Kotlin bawaan (built-in Kotlin), sehingga
// plugin `org.jetbrains.kotlin.android` TIDAK diperlukan. Versi Kotlin Gradle
// Plugin disejajarkan otomatis dengan versi plugin Compose di bawah ini.
plugins {
    alias(libs.plugins.android.application) apply false
    alias(libs.plugins.android.library) apply false
    alias(libs.plugins.kotlin.compose) apply false
}
