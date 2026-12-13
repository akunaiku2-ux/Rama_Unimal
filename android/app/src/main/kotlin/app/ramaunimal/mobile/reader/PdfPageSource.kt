package app.ramaunimal.mobile.reader

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.pdf.PdfRenderer
import android.os.ParcelFileDescriptor
import java.io.File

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

    private val descriptor: ParcelFileDescriptor =
        ParcelFileDescriptor.open(file, ParcelFileDescriptor.MODE_READ_ONLY)
    private val renderer: PdfRenderer = PdfRenderer(descriptor)

    override val pageCount: Int
        get() = renderer.pageCount

    override fun render(pageIndex: Int, widthPx: Int): Bitmap? {
        if (pageIndex !in 0 until pageCount || widthPx <= 0) return null
        val page = renderer.openPage(pageIndex)
        try {
            val skala = widthPx.toFloat() / page.width.toFloat()
            val tinggi = (page.height * skala).toInt().coerceAtLeast(1)
            val bitmap = Bitmap.createBitmap(widthPx, tinggi, Bitmap.Config.ARGB_8888)
            Canvas(bitmap).drawColor(Color.WHITE)
            page.render(bitmap, null, null, PdfRenderer.Page.RENDER_MODE_FOR_DISPLAY)
            return bitmap
        } catch (_: Throwable) {
            // Tangkap Error juga (D-029) — kegagalan render jatuh ke null,
            // bukan force close.
            return null
        } finally {
            page.close()
        }
    }

    override fun close() {
        renderer.close()
        descriptor.close()
    }
}
