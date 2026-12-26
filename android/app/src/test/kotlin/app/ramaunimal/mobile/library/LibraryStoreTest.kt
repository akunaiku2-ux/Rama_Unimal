package app.ramaunimal.mobile.library

import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** Uji gudang tab Tersimpan — murni berkas lokal, tanpa jaringan. */
class LibraryStoreTest {

    private fun folderTemp(): File =
        File.createTempFile("library-store-", "").apply {
            delete()
            mkdir()
            deleteOnExit()
        }

    @Test
    fun daftarBerkas_pdf_dan_epub_terisi_urut_terbaru() {
        val dir = folderTemp()
        File(dir, "a.pdf").apply { writeText("isi"); setLastModified(1_000L) }
        File(dir, "b.PDF").apply { writeText("isi"); setLastModified(3_000L) }
        File(dir, "buku.epub").apply { writeText("isi"); setLastModified(4_000L) }
        File(dir, "c.txt").apply { writeText("bukan pdf"); setLastModified(9_000L) }
        File(dir, "kosong.pdf").apply { setLastModified(8_000L) } // 0 byte — bukan unduhan

        val hasil = LibraryStore.daftarBerkas(dir)

        assertEquals(listOf("buku.epub", "b.PDF", "a.pdf"), hasil.map { it.name })
    }

    @Test
    fun daftarBerkas_folder_tidak_ada_jadi_kosong() {
        val hilang = File(folderTemp(), "tak-ada")
        assertEquals(emptyList<File>(), LibraryStore.daftarBerkas(hilang))
    }

    @Test
    fun importDocument_memvalidasi_signature_nama_dan_duplikat() {
        val dir = folderTemp()
        val first = LibraryStore.importDocument("%PDF-1.7 isi".byteInputStream(), "../skripsi?.pdf", dir)
        val second = LibraryStore.importDocument("%PDF-1.7 isi".byteInputStream(), "../skripsi?.pdf", dir)

        assertEquals("skripsi.pdf", first.name)
        assertEquals("skripsi (2).pdf", second.name)
        assertTrue(first.readText().startsWith("%PDF"))
    }

    @Test
    fun importDocument_menolak_format_dan_signature_palsu_tanpa_part() {
        val dir = folderTemp()
        org.junit.Assert.assertThrows(IllegalArgumentException::class.java) {
            LibraryStore.importDocument("bukan zip".byteInputStream(), "buku.epub", dir)
        }
        org.junit.Assert.assertThrows(IllegalArgumentException::class.java) {
            LibraryStore.importDocument("isi".byteInputStream(), "catatan.txt", dir)
        }
        assertEquals(emptyList<String>(), dir.list()?.toList())
    }

    @Test
    fun hapus_buang_berkas_dan_idempoten() {
        val dir = folderTemp()
        val f = File(dir, "x.pdf").apply { writeText("isi") }

        assertTrue(LibraryStore.hapus(f))
        assertFalse(f.exists())
        // Panggilan kedua tetap sukses (berkas sudah tiada).
        assertTrue(LibraryStore.hapus(f))
    }
}
