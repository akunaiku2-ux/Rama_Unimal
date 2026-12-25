package app.ramaunimal.mobile.reader

import java.io.Closeable
import java.io.File
import java.net.URI
import java.util.zip.ZipFile
import javax.xml.parsers.DocumentBuilderFactory
import org.w3c.dom.Element

/** Pembaca EPUB 2/3 lokal minimal: container → OPF manifest/spine → bab teks. */
class EpubBook private constructor(
    private val archive: ZipFile,
    private val chapters: List<Chapter>,
) : Closeable {
    data class Chapter(val title: String, val text: String)

    val chapterCount: Int get() = chapters.size

    fun chapter(index: Int): Chapter? = chapters.getOrNull(index)

    override fun close() = archive.close()

    companion object {
        private const val MAX_ENTRY_BYTES = 2 * 1024 * 1024
        private const val MAX_CHAPTERS = 2_000

        fun open(file: File): EpubBook {
            require(file.isFile && file.length() > 0L) { "EPUB tidak ditemukan" }
            val zip = ZipFile(file)
            try {
                val container = parseXml(readEntry(zip, "META-INF/container.xml"))
                val rootfile = container.getElementsByTagNameNS("*", "rootfile")
                    .item(0) as? Element ?: error("container EPUB tidak valid")
                val opfPath = normalizeEntry(rootfile.getAttribute("full-path"))
                val opf = parseXml(readEntry(zip, opfPath))
                val base = opfPath.substringBeforeLast('/', "")
                val manifest = buildMap {
                    val nodes = opf.getElementsByTagNameNS("*", "item")
                    for (i in 0 until nodes.length) {
                        val item = nodes.item(i) as Element
                        val media = item.getAttribute("media-type")
                        if (media == "application/xhtml+xml" || media == "text/html") {
                            put(item.getAttribute("id"), resolveEntry(base, item.getAttribute("href")))
                        }
                    }
                }
                val chapters = mutableListOf<Chapter>()
                val spine = opf.getElementsByTagNameNS("*", "itemref")
                require(spine.length <= MAX_CHAPTERS) { "EPUB memiliki terlalu banyak bab" }
                for (i in 0 until spine.length) {
                    val id = (spine.item(i) as Element).getAttribute("idref")
                    val path = manifest[id] ?: continue
                    val document = parseXml(readEntry(zip, path))
                    val title = document.getElementsByTagNameNS("*", "title")
                        .item(0)?.textContent?.trim().orEmpty().ifBlank { "Bab ${i + 1}" }
                    val body = document.getElementsByTagNameNS("*", "body").item(0)
                    val text = body?.textContent.orEmpty()
                        .replace(Regex("[\\t\\r ]+"), " ")
                        .replace(Regex("\\n\\s*\\n+"), "\n\n")
                        .trim()
                    if (text.isNotBlank()) chapters += Chapter(title, text)
                }
                require(chapters.isNotEmpty()) { "EPUB tidak memiliki bab yang dapat dibaca" }
                return EpubBook(zip, chapters)
            } catch (failure: Throwable) {
                zip.close()
                throw failure
            }
        }

        private fun readEntry(zip: ZipFile, name: String): ByteArray {
            val safe = normalizeEntry(name)
            val entry = zip.getEntry(safe) ?: error("Entri EPUB tidak ditemukan")
            require(!entry.isDirectory && entry.size <= MAX_ENTRY_BYTES) { "Entri EPUB terlalu besar" }
            return zip.getInputStream(entry).use { input ->
                val output = java.io.ByteArrayOutputStream()
                val buffer = ByteArray(8 * 1024)
                var total = 0
                while (true) {
                    val count = input.read(buffer)
                    if (count < 0) break
                    total += count
                    require(total <= MAX_ENTRY_BYTES) { "Entri EPUB terlalu besar" }
                    output.write(buffer, 0, count)
                }
                output.toByteArray()
            }
        }

        private fun parseXml(bytes: ByteArray) = DocumentBuilderFactory.newInstance().apply {
            isNamespaceAware = true
            setFeature("http://apache.org/xml/features/disallow-doctype-decl", true)
            setFeature("http://xml.org/sax/features/external-general-entities", false)
            setFeature("http://xml.org/sax/features/external-parameter-entities", false)
            setAttribute("http://javax.xml.XMLConstants/property/accessExternalDTD", "")
            setAttribute("http://javax.xml.XMLConstants/property/accessExternalSchema", "")
        }.newDocumentBuilder().parse(bytes.inputStream())

        private fun resolveEntry(base: String, href: String): String {
            val cleanHref = href.substringBefore('#')
            return normalizeEntry(if (base.isBlank()) cleanHref else "$base/$cleanHref")
        }

        private fun normalizeEntry(raw: String): String {
            val normalized = URI(null, null, "/$raw", null).normalize().path.removePrefix("/")
            require(normalized.isNotBlank() && !normalized.startsWith("../") && !normalized.contains("/../")) {
                "Jalur EPUB tidak aman"
            }
            return normalized
        }
    }
}
