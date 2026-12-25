package app.ramaunimal.mobile.reader

import java.io.File
import java.util.zip.ZipEntry
import java.util.zip.ZipOutputStream
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Test

class EpubBookTest {
    @Test
    fun `membaca urutan spine dan teks bab`() {
        val file = epub(
            mapOf(
                "META-INF/container.xml" to container("OPS/book.opf"),
                "OPS/book.opf" to opf("chapter.xhtml"),
                "OPS/chapter.xhtml" to """<html xmlns="http://www.w3.org/1999/xhtml"><head><title>Pendahuluan</title></head><body><h1>Halo</h1><p>Dunia EPUB.</p></body></html>""",
            ),
        )
        EpubBook.open(file).use { book ->
            assertEquals(1, book.chapterCount)
            assertEquals("Pendahuluan", book.chapter(0)?.title)
            assertEquals("HaloDunia EPUB.", book.chapter(0)?.text)
        }
    }

    @Test
    fun `menolak arsip tanpa bab terbaca`() {
        val file = epub(
            mapOf(
                "META-INF/container.xml" to container("book.opf"),
                "book.opf" to """<package xmlns="http://www.idpf.org/2007/opf"><manifest/><spine/></package>""",
            ),
        )
        assertThrows(IllegalArgumentException::class.java) { EpubBook.open(file) }
    }

    private fun epub(entries: Map<String, String>): File =
        File.createTempFile("reader", ".epub").apply {
            deleteOnExit()
            ZipOutputStream(outputStream()).use { zip ->
                entries.forEach { (name, content) ->
                    zip.putNextEntry(ZipEntry(name))
                    zip.write(content.toByteArray())
                    zip.closeEntry()
                }
            }
        }

    private fun container(path: String) = """<?xml version="1.0"?><container xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="$path"/></rootfiles></container>"""

    private fun opf(href: String) = """<?xml version="1.0"?><package xmlns="http://www.idpf.org/2007/opf"><manifest><item id="c1" href="$href" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"""
}
