package app.ramaunimal.mobile.library

import java.io.File

/**
 * Gudang berkas tab Tersimpan — murni Kotlin (tanpa Android), diuji unit JVM.
 *
 * Berkas hasil unduhan dari layar detail hidup di `<filesDir>/baca/`.
 * Tab Tersimpan hanya menampilkan PDF (aplikasi ini pembaca PDF) yang
 * masih terisi; urutan terbaru lebih dulu. Penghapusan membuang berkas
 * dari disk — unduhan lama bisa diambil ulang dari detail karya.
 */
object LibraryStore {
    /** Folder bersama untuk semua unduhan pembaca. */
    fun folder(filesDir: File): File = File(filesDir, "baca")

    /** Daftar PDF terisi di [folder], terbaru lebih dulu; kosong bila folder tiada. */
    fun daftarPdf(folder: File): List<File> =
        folder
            .listFiles()
            ?.filter { it.isFile && it.length() > 0L && it.name.endsWith(".pdf", ignoreCase = true) }
            ?.sortedByDescending { it.lastModified() }
            ?: emptyList()

    /** Hapus satu berkas; `true` bila sesudah panggilan berkas tiada. */
    fun hapus(file: File): Boolean = !file.exists() || file.delete()
}
