package app.ramaunimal.mobile.core.bridge

import uniffi.rama.DownloadedDoc
import uniffi.rama.coreVersion as ffiCoreVersion
import uniffi.rama.downloadDocument as ffiDownloadDocument

/**
 * Jembatan tipis ke inti Rust native. Saat ini hanya `coreVersion` (F1) dan
 * `downloadDocument` (F5) — pemakaian JNI/Libloading menyusul saat inti F2
 * menyatu dengan Gradle.
 */
object RamaCore {
    /** Versi inti Rust, diambil dari binding FFI hasil bindgen (F1). */
    fun coreVersion(): String = ffiCoreVersion()

    /**
     * Unduh satu dokumen lewat inti Rust (klien sopan, host RAMA saja,
     * anggaran per sesi). Tujuan [destPath] ditulis ulang dengan aman
     * (tmp + rename); kegagalan FFI melempar exception turunan uniffi.
     */
    suspend fun downloadDocument(
        url: String,
        destPath: String,
    ): DownloadedDoc = ffiDownloadDocument(url, destPath)
}
