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
    fun daftarPdf_pdf_dan_epub_terisi_urut_terbaru() {
        val dir = folderTemp()
        File(dir, "a.pdf").apply { writeText("isi"); setLastModified(1_000L) }
        File(dir, "b.PDF").apply { writeText("isi"); setLastModified(3_000L) }
        File(dir, "buku.epub").apply { writeText("isi"); setLastModified(4_000L) }
        File(dir, "c.txt").apply { writeText("bukan pdf"); setLastModified(9_000L) }
        File(dir, "kosong.pdf").apply { setLastModified(8_000L) } // 0 byte — bukan unduhan

        val hasil = LibraryStore.daftarPdf(dir)

        assertEquals(listOf("buku.epub", "b.PDF", "a.pdf"), hasil.map { it.name })
    }

    @Test
    fun daftarPdf_folder_tidak_ada_jadi_kosong() {
        val hilang = File(folderTemp(), "tak-ada")
        assertEquals(emptyList<File>(), LibraryStore.daftarPdf(hilang))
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
