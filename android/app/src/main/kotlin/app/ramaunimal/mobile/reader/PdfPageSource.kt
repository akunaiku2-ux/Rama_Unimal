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

    fun render(
        pageIndex: Int,
        widthPx: Int,
    ): Bitmap?

    fun close()
}

/**
 * Sumber halaman PDF nyata di balik [PageSource] — membungkus
 * `android.graphics.pdf.PdfRenderer` (platform, tanpa dependensi baru).
 *
 * `PdfRenderer` tidak aman-thread: panggil dari SATU thread (mis.
 * `Dispatchers.IO` di dalam `LaunchedEffect`) dan tutup saat layar keluar.
 */
class PdfPageSource(
    file: File,
) : PageSource {
    private companion object {
        // Batas keras mencegah satu halaman PDF memesan ratusan MB bitmap.
        const val MAX_BITMAP_DIMENSION = 8_192
        const val MAX_BITMAP_PIXELS = 12_000_000L
    }

    private val descriptor: ParcelFileDescriptor =
        ParcelFileDescriptor.open(file, ParcelFileDescriptor.MODE_READ_ONLY)
    private val renderer: PdfRenderer =
        try {
            PdfRenderer(descriptor)
        } catch (failure: Throwable) {
            // Jangan biarkan descriptor bocor bila file rusak atau renderer gagal
            // diinisialisasi. Galat asli tetap diteruskan ke pemanggil.
            try {
                descriptor.close()
            } catch (closeFailure: Throwable) {
                failure.addSuppressed(closeFailure)
            }
            throw failure
        }

    private var closed = false

    @get:Synchronized
    override val pageCount: Int
        get() = if (closed) 0 else renderer.pageCount

    @Synchronized
    override fun render(
        pageIndex: Int,
        widthPx: Int,
    ): Bitmap? {
        if (closed || pageIndex !in 0 until renderer.pageCount || widthPx <= 0) return null
        val page =
            try {
                renderer.openPage(pageIndex)
            } catch (_: RuntimeException) {
                return null
            }
        var bitmap: Bitmap? = null
        try {
            val pageWidth = page.width
            val pageHeight = page.height
            if (pageWidth <= 0 || pageHeight <= 0) return null

            // Pertahankan rasio halaman sambil membatasi sisi terpanjang dan
            // total piksel; ARGB_8888 memakai sekitar 4 byte per piksel.
            val maxWidthByPixels =
                sqrt(
                    MAX_BITMAP_PIXELS.toDouble() * pageWidth.toDouble() / pageHeight.toDouble(),
                )
            val maxWidthByHeight =
                MAX_BITMAP_DIMENSION.toDouble() * pageWidth.toDouble() / pageHeight.toDouble()
            val renderWidth =
                minOf(
                    widthPx.toDouble(),
                    MAX_BITMAP_DIMENSION.toDouble(),
                    maxWidthByPixels,
                    maxWidthByHeight,
                ).toInt().coerceAtLeast(1)
            val renderHeight =
                (pageHeight.toDouble() * renderWidth / pageWidth)
                    .toInt()
                    .coerceAtLeast(1)
            if (renderHeight > MAX_BITMAP_DIMENSION ||
                renderWidth.toLong() * renderHeight.toLong() > MAX_BITMAP_PIXELS
            ) {
                return null
            }

            val hasil = Bitmap.createBitmap(renderWidth, renderHeight, Bitmap.Config.ARGB_8888)
            bitmap = hasil
            Canvas(hasil).drawColor(Color.WHITE)
            page.render(hasil, null, null, PdfRenderer.Page.RENDER_MODE_FOR_DISPLAY)
            return hasil
        } catch (_: RuntimeException) {
            // Lepaskan bitmap bila render gagal; Error serius seperti OOM
            // tidak ditelan dan tetap diteruskan ke pemanggil.
            bitmap?.recycle()
            return null
        } finally {
            page.close()
        }
    }

    @Synchronized
    override fun close() {
        if (closed) return
        closed = true
        try {
            renderer.close()
        } finally {
            // Descriptor tetap ditutup walaupun renderer.close() gagal.
            descriptor.close()
        }
    }
}
