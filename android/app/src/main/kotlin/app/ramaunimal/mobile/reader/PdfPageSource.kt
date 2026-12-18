package app.ramaunimal.mobile.reader

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.pdf.PdfRenderer
import android.os.ParcelFileDescriptor
import java.io.File
import kotlin.math.sqrt

/** Kontrak sumber halaman untuk layer UI (diuji lewat fake pada model). */
interface PageSource {
    val pageCount: Int
    fun render(pageIndex: Int, widthPx: Int): Bitmap?
    fun close()
}

/**
 * Sumber halaman PDF nyata di balik [PageSource] — membungkus
 * `android.graphics.pdf.PdfRenderer` (platform, tanpa dependensi baru).
 *
 * `PdfRenderer` tidak aman-thread: panggil dari SATU thread (mis.
 * `Dispatchers.IO` di dalam `LaunchedEffect`) dan tutup saat layar keluar.
 */
class PdfPageSource(file: File) : PageSource {

    private companion object {
        // Batas keras mencegah satu halaman PDF memesan ratusan MB bitmap.
        const val MAX_BITMAP_DIMENSION = 8_192
        const val MAX_BITMAP_PIXELS = 12_000_000L
    }

    private val descriptor: ParcelFileDescriptor =
        ParcelFileDescriptor.open(file, ParcelFileDescriptor.MODE_READ_ONLY)
    private val renderer: PdfRenderer = PdfRenderer(descriptor)

    @get:Synchronized
    override val pageCount: Int
        get() = renderer.pageCount

    @Synchronized
    override fun render(pageIndex: Int, widthPx: Int): Bitmap? {
        if (pageIndex !in 0 until pageCount || widthPx <= 0) return null
        val page = try {
            renderer.openPage(pageIndex)
        } catch (_: RuntimeException) {
            return null
        }
        try {
            val pageWidth = page.width
            val pageHeight = page.height
            if (pageWidth <= 0 || pageHeight <= 0) return null

            // Pertahankan rasio halaman sambil membatasi sisi terpanjang dan
            // total piksel; ARGB_8888 memakai sekitar 4 byte per piksel.
            val maxWidthByPixels = sqrt(
                MAX_BITMAP_PIXELS.toDouble() * pageWidth.toDouble() / pageHeight.toDouble(),
            )
            val maxWidthByHeight =
                MAX_BITMAP_DIMENSION.toDouble() * pageWidth.toDouble() / pageHeight.toDouble()
            val renderWidth = minOf(
                widthPx.toDouble(),
                MAX_BITMAP_DIMENSION.toDouble(),
                maxWidthByPixels,
                maxWidthByHeight,
            ).toInt().coerceAtLeast(1)
            val renderHeight = (pageHeight.toDouble() * renderWidth / pageWidth)
                .toInt().coerceAtLeast(1)
            if (renderHeight > MAX_BITMAP_DIMENSION ||
                renderWidth.toLong() * renderHeight.toLong() > MAX_BITMAP_PIXELS
            ) {
                return null
            }

            val bitmap = Bitmap.createBitmap(renderWidth, renderHeight, Bitmap.Config.ARGB_8888)
            Canvas(bitmap).drawColor(Color.WHITE)
            page.render(bitmap, null, null, PdfRenderer.Page.RENDER_MODE_FOR_DISPLAY)
            return bitmap
        } catch (_: RuntimeException) {
            // Kesalahan platform/render ditampilkan sebagai kegagalan halaman;
            // Error serius tidak ditelan secara umum seperti OutOfMemoryError.
            return null
        } finally {
            page.close()
        }
    }

    @Synchronized
    override fun close() {
        renderer.close()
        descriptor.close()
    }
}
