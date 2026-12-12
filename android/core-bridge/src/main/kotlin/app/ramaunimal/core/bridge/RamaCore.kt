package app.ramaunimal.core.bridge

import uniffi.rama.coreVersion as ffiCoreVersion

/**
 * Pintu masuk Kotlin ke inti Rust.
 *
 * Kotlin tidak boleh berisi logika domain; semua data dan aturan bisnis datang
 * dari Rust lewat binding UniFFI yang di-generate.
 */
object RamaCore {

    /** Versi semantik inti Rust, misalnya "0.1.0". */
    fun coreVersion(): String = ffiCoreVersion()
}
