package app.ramaunimal.mobile.library

import java.io.File
import java.io.InputStream

/** Gudang PDF/EPUB lokal tab Tersimpan, tanpa data akun atau jaringan. */
object LibraryStore {
    private const val MAX_IMPORT_BYTES = 64L * 1024L * 1024L

    fun folder(filesDir: File): File = File(filesDir, "baca")

    fun daftarBerkas(folder: File): List<File> =
        folder.listFiles()
            ?.filter { it.isFile && it.length() > 0L && it.isReadableDocument() }
            ?.sortedByDescending { it.lastModified() }
            ?: emptyList()

    /**
     * Salin dokumen dari picker ke sandbox. Nama dibersihkan, ukuran dibatasi,
     * dan signature diperiksa sebelum rename atomik agar berkas parsial tak tampil.
     */
    fun importDocument(input: InputStream, displayName: String, folder: File): File {
        folder.mkdirs()
        require(folder.isDirectory) { "Folder penyimpanan tidak tersedia" }
        val extension = when {
            displayName.endsWith(".pdf", ignoreCase = true) -> ".pdf"
            displayName.endsWith(".epub", ignoreCase = true) -> ".epub"
            else -> throw IllegalArgumentException("Format berkas tidak didukung")
        }
        val base = displayName.dropLast(extension.length)
            .replace(Regex("[^A-Za-z0-9._ -]"), "_")
            .trim('.', ' ', '_')
            .take(100)
            .ifBlank { "dokumen" }
        val destination = uniqueDestination(folder, base, extension)
        val partial = File(folder, ".${destination.name}.part")
        try {
            partial.outputStream().buffered().use { output ->
                val buffer = ByteArray(16 * 1024)
                var total = 0L
                while (true) {
                    val count = input.read(buffer)
                    if (count < 0) break
                    total += count
                    require(total <= MAX_IMPORT_BYTES) { "Berkas melebihi batas 64 MiB" }
                    output.write(buffer, 0, count)
                }
            }
            require(partial.hasSignature(extension)) { "Isi berkas tidak sesuai format" }
            require(partial.renameTo(destination)) { "Berkas gagal disimpan" }
            return destination
        } finally {
            partial.delete()
        }
    }

    fun hapus(file: File): Boolean = !file.exists() || file.delete()

    private fun File.isReadableDocument(): Boolean =
        name.endsWith(".pdf", ignoreCase = true) || name.endsWith(".epub", ignoreCase = true)

    private fun File.hasSignature(extension: String): Boolean {
        val head = inputStream().use { input -> ByteArray(4).also { input.read(it) } }
        return when (extension) {
            ".pdf" -> head.contentEquals(byteArrayOf(0x25, 0x50, 0x44, 0x46))
            ".epub" -> head[0] == 0x50.toByte() && head[1] == 0x4b.toByte()
            else -> false
        }
    }

    private fun uniqueDestination(folder: File, base: String, extension: String): File {
        var candidate = File(folder, "$base$extension")
        var suffix = 2
        while (candidate.exists()) {
            candidate = File(folder, "$base ($suffix)$extension")
            suffix++
        }
        return candidate
    }
}
