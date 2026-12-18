package app.ramaunimal.mobile.ui.reader

import android.graphics.Bitmap
import androidx.compose.foundation.Image
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.gestures.detectTransformGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.ramaunimal.core.designsystem.icon.Sym
import app.ramaunimal.core.designsystem.theme.tabularNumbers
import app.ramaunimal.mobile.R
import app.ramaunimal.mobile.core.bridge.RamaCore
import app.ramaunimal.mobile.reader.PageSource
import app.ramaunimal.mobile.reader.PdfPageSource
import app.ramaunimal.mobile.reader.ReaderModel
import app.ramaunimal.mobile.reader.ReaderState
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.io.File

/**
 * URL PDF contoh — tautan nyata dari hasil inspeksi F1 (laporan 06-item,
 * `01-Panduan-Mendaftar-Akun-di-RAMA-Unimal.pdf`); dipakai untuk menguji
 * alur unduh → baca ujung-ke-ujung tanpa data fiktif.
 */
private const val CONTOH_PDF_URL =
    "https://rama.unimal.ac.id/id/eprint/1/1/01-Panduan-Mendaftar-Akun-di-RAMA-Unimal.pdf"

/**
 * Layar baca PDF (F5): merender halaman dengan `PdfRenderer` platform.
 * Tanpa WebView, tanpa dependensi Gradle baru.
 *
 * Dua jalur: (1) `filePath` diberikan — berkas hasil unduhan dari layar
 * detail langsung dibuka tanpa unduh ulang; (2) tanpa `filePath` —
 * mengunduh PDF contoh lewat inti Rust (klien sopan, host RAMA saja).
 * Galat menjadi status gagal + tombol coba lagi (tanpa force close).
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ReaderRoute(
    onBack: () -> Unit,
    modifier: Modifier = Modifier,
    filePath: String? = null,
) {
    val model = remember { ReaderModel() }
    val scope = rememberCoroutineScope()
    val context = LocalContext.current

    var state by remember { mutableStateOf<ReaderState>(ReaderState.Idle) }
    var bitmap by remember { mutableStateOf<Bitmap?>(null) }
    var sumber by remember { mutableStateOf<PageSource?>(null) }
    var mengunduh by remember { mutableStateOf(false) }
    var lebarPx by remember { mutableStateOf(0) }
    var zoom by remember { mutableStateOf(1f) }
    var geser by remember { mutableStateOf(Offset.Zero) }

    LaunchedEffect(model) {
        model.onChange = { next ->
            state = next
            if (next !is ReaderState.Ready) bitmap = null
        }
    }

    // Render halaman aktif — satu thread IO (PdfRenderer tidak aman-thread).
    LaunchedEffect(state, lebarPx) {
        val s = state
        val src = sumber
        if (s is ReaderState.Ready && src != null && lebarPx > 0) {
            val hasil = withContext(Dispatchers.IO) { src.render(s.pageIndex, lebarPx) }
            if (hasil != null) {
                bitmap = hasil
                zoom = 1f
                geser = Offset.Zero
            } else {
                model.fail("render")
            }
        }
    }

    DisposableEffect(Unit) {
        onDispose {
            sumber?.close()
            sumber = null
            model.onChange = null
        }
    }

    fun mulaiUnduh() {
        scope.launch {
            mengunduh = true
            model.loading()
            try {
                val dest = File(context.filesDir, "baca/contoh-panduan.pdf")
                val (src, jumlah) =
                    withContext(Dispatchers.IO) {
                        RamaCore.downloadDocument(CONTOH_PDF_URL, dest.absolutePath)
                        val baru = PdfPageSource(dest)
                        baru to baru.pageCount
                    }
                sumber?.close()
                sumber = src
                model.opened(jumlah)
            } catch (e: kotlinx.coroutines.CancellationException) {
                throw e
            } catch (_: LinkageError) {
                model.fail("download")
            } catch (_: Exception) {
                model.fail("download")
            } finally {
                mengunduh = false
            }
        }
    }

    fun bukaBerkas(file: File) {
        scope.launch {
            mengunduh = true
            model.loading()
            try {
                val (src, jumlah) =
                    withContext(Dispatchers.IO) {
                        val baru = PdfPageSource(file)
                        baru to baru.pageCount
                    }
                sumber?.close()
                sumber = src
                model.opened(jumlah)
            } catch (e: kotlinx.coroutines.CancellationException) {
                throw e
            } catch (_: LinkageError) {
                model.fail("download")
            } catch (_: Exception) {
                model.fail("download")
            } finally {
                mengunduh = false
            }
        }
    }

    fun cobaLagi() {
        val src = sumber
        if (src != null) {
            model.opened(src.pageCount)
        } else if (filePath != null) {
            bukaBerkas(File(filePath))
        } else {
            mulaiUnduh()
        }
    }

    // Berkas dari layar detail: bila sudah ada, langsung tampilkan tanpa
    // unduh; bila hilang (aplikasi dibersihkan), jatuh ke status gagal.
    LaunchedEffect(filePath) {
        if (filePath != null) {
            val f = File(filePath)
            if (f.exists() && f.length() > 0L) {
                bukaBerkas(f)
            } else {
                model.fail("missing")
            }
        }
    }

    Scaffold(
        contentWindowInsets = WindowInsets(0.dp, 0.dp, 0.dp, 0.dp),
        modifier = modifier.fillMaxSize(),
        topBar = {
            TopAppBar(
                title = {
                    val s = state
                    if (s is ReaderState.Ready) {
                        Text(
                            text =
                                stringResource(
                                    R.string.reader_page_of,
                                    s.pageIndex + 1,
                                    s.pageCount,
                                ),
                            style = MaterialTheme.typography.titleMedium.tabularNumbers(),
                        )
                    } else {
                        Text(stringResource(R.string.reader_title))
                    }
                },
                navigationIcon = {
                    IconButton(onClick = onBack) {
                        Icon(
                            imageVector = Sym.ArrowBack,
                            contentDescription = stringResource(R.string.action_back),
                        )
                    }
                },
            )
        },
    ) { innerPadding ->
        val isi =
            Modifier
                .fillMaxSize()
                .padding(innerPadding)
        when (val s = state) {
            is ReaderState.Idle -> {
                KolomTengah(modifier = isi) {
                    Text(
                        text = stringResource(R.string.reader_idle_note),
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    Button(
                        onClick = { mulaiUnduh() },
                        enabled = !mengunduh,
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Text(stringResource(R.string.reader_download_sample))
                    }
                }
            }

            is ReaderState.Loading -> {
                KolomTengah(modifier = isi) {
                    CircularProgressIndicator(modifier = Modifier.size(36.dp))
                    Text(
                        text = stringResource(R.string.reader_downloading),
                        style = MaterialTheme.typography.bodyMedium,
                    )
                }
            }

            is ReaderState.Failed -> {
                KolomTengah(modifier = isi) {
                    Text(
                        text =
                            stringResource(
                                when (s.reason) {
                                    "empty" -> R.string.reader_error_empty
                                    "render" -> R.string.reader_error_render
                                    "missing" -> R.string.reader_not_found
                                    else -> R.string.reader_error_download
                                },
                            ),
                        style = MaterialTheme.typography.bodyMedium,
                    )
                    Button(onClick = { cobaLagi() }, modifier = Modifier.fillMaxWidth()) {
                        Text(stringResource(R.string.reader_retry))
                    }
                }
            }

            is ReaderState.Ready -> {
                val gambar = bitmap
                Box(
                    modifier =
                        isi
                            .onSizeChanged { lebarPx = it.width }
                            .pointerInput(s.pageCount) {
                                detectTransformGestures { _, pan, zoomDelta, _ ->
                                    val zBaru = (zoom * zoomDelta).coerceIn(1f, 4f)
                                    zoom = zBaru
                                    // Geser-pijah aktif hanya saat zoom > 1;
                                    // batas = setengah kelebihan gambar terhadap
                                    // layar (asal tengah) sehingga tepi tak pernah
                                    // meninggalkan viewport. Saat zoom kembali 1,
                                    // batas 0 otomatis men-reset geser (no.20).
                                    val batasX = size.width * (zBaru - 1f) / 2f
                                    val batasY = size.height * (zBaru - 1f) / 2f
                                    geser =
                                        Offset(
                                            (geser.x + pan.x).coerceIn(-batasX, batasX),
                                            (geser.y + pan.y).coerceIn(-batasY, batasY),
                                        )
                                }
                            }.pointerInput(s.pageIndex) {
                                detectTapGestures { offset ->
                                    when {
                                        offset.x < size.width / 3f -> model.previousPage()
                                        offset.x > size.width * 2f / 3f -> model.nextPage()
                                    }
                                }
                            },
                    contentAlignment = Alignment.Center,
                ) {
                    if (gambar != null) {
                        Image(
                            bitmap = gambar.asImageBitmap(),
                            contentDescription = null,
                            modifier =
                                Modifier.graphicsLayer(
                                    scaleX = zoom,
                                    scaleY = zoom,
                                    translationX = geser.x,
                                    translationY = geser.y,
                                ),
                            contentScale = ContentScale.Fit,
                        )
                    } else {
                        CircularProgressIndicator(modifier = Modifier.size(36.dp))
                    }
                    Row(
                        modifier =
                            Modifier
                                .align(Alignment.BottomCenter)
                                .padding(12.dp)
                                .fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                    ) {
                        IconButton(
                            onClick = { model.previousPage() },
                            enabled = s.pageIndex > 0,
                        ) {
                            Icon(
                                imageVector = Sym.ArrowBack,
                                contentDescription = stringResource(R.string.reader_prev),
                            )
                        }
                        IconButton(
                            onClick = { model.nextPage() },
                            enabled = s.pageIndex + 1 < s.pageCount,
                        ) {
                            Icon(
                                imageVector = Sym.ChevronRight,
                                contentDescription = stringResource(R.string.reader_next),
                            )
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun KolomTengah(
    modifier: Modifier = Modifier,
    content: @Composable ColumnScope.() -> Unit,
) {
    Column(
        modifier = modifier.padding(24.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp, Alignment.CenterVertically),
        horizontalAlignment = Alignment.CenterHorizontally,
        content = content,
    )
}
