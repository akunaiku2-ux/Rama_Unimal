package app.ramaunimal.core.bridge

import uniffi.rama.LoginOutcome
import uniffi.rama.coreVersion as ffiCoreVersion
import uniffi.rama.loginDashboard as ffiLoginDashboard

/**
 * Pintu masuk Kotlin ke inti Rust.
 *
 * Kotlin tidak boleh berisi logika domain; semua data dan aturan bisnis datang
 * dari Rust lewat binding UniFFI yang di-generate.
 */
object RamaCore {

    /** Versi semantik inti Rust, misalnya "0.1.0". */
    fun coreVersion(): String = ffiCoreVersion()

    /**
     * Login akun RAMA (HTTP Basic) lalu kembalikan struktur dashboard
     * baca-saja (label + href navigasi). Kredensial hanya untuk satu
     * panggilan ini dan tidak pernah disimpan; kegagalan datang sebagai
     * [LoginOutcome.reason] — `"auth" | "network" | "budget" | "internal"`
     * — bukan exception.
     */
    suspend fun loginDashboard(username: String, password: String): LoginOutcome =
        ffiLoginDashboard(username, password)
}
