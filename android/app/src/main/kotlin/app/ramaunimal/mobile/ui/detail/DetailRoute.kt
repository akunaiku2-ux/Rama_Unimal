package app.ramaunimal.mobile.ui.detail

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.material3.Button
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.ramaunimal.core.bridge.RamaCore as Core
import app.ramaunimal.core.designsystem.icon.Sym
import app.ramaunimal.core.designsystem.theme.tabularNumbers
import app.ramaunimal.mobile.R
import app.ramaunimal.mobile.core.bridge.RamaCore as Native
import app.ramaunimal.mobile.ui.components.ErrorBox
import app.ramaunimal.mobile.ui.components.LoadState
import app.ramaunimal.mobile.ui.components.LoadingBox
import app.ramaunimal.mobile.ui.components.SectionHeader
import app.ramaunimal.mobile.ui.components.muatDenganUlang
import java.io.File
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import uniffi.rama.FileRef
import uniffi.rama.ItemDetail

/**
 * Layar detail karya — **data nyata** dari JSON export RAMA (judul,
 * penulis, tanggal, departemen, subjek, abstrak, berkas unduh).
 * Tombol "Baca PDF" dan per-bkas mengunduh lewat inti Rust lalu membuka
 * pembaca dengan berkas hasil unduh. Galat menjadi [LoadState.Err]
 * atau pesan unduh (tanpa force close, D-029).
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun DetailRoute(
    itemId: String,
    onBack: () -> Unit,
    onOpenReader: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    var detail by remember { mutableStateOf<LoadState<ItemDetail>>(LoadState.Loading) }
    var muatUlang by remember { mutableIntStateOf(0) }

    LaunchedEffect(itemId, muatUlang) {
        detail = LoadState.Loading
        detail = try {
            LoadState.Ok(muatDenganUlang { Core.itemDetail(itemId) })
        } catch (e: Exception) {
            LoadState.Err(e.message.orEmpty())
        }
    }

    Scaffold(
        contentWindowInsets = WindowInsets(0.dp, 0.dp, 0.dp, 0.dp),
        modifier = modifier.fillMaxSize(),
        topBar = {
            TopAppBar(
                title = { Text(stringResource(R.string.detail_title)) },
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
        val contentModifier = Modifier
            .fillMaxSize()
            .padding(innerPadding)
        when (val s = detail) {
            is LoadState.Loading -> LoadingBox(modifier = contentModifier)
            is LoadState.Err -> ErrorBox(
                message = s.message.ifBlank { stringResource(R.string.load_error) },
                onRetry = { muatUlang++ },
                modifier = contentModifier,
            )

            is LoadState.Ok -> DetailContent(
                detail = s.data,
                onOpenReader = onOpenReader,
                modifier = contentModifier,
            )
        }
    }
}

@Composable
private fun DetailContent(
    detail: ItemDetail,
    onOpenReader: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var mengunduh by remember { mutableStateOf<String?>(null) }
    var sitasiDisalin by remember { mutableStateOf(false) }
    var galatUnduh by remember { mutableStateOf(false) }
    var tersimpan by remember { mutableStateOf<String?>(null) }

    fun unduh(file: FileRef, buka: Boolean) {
        if (mengunduh != null) return
        galatUnduh = false
        tersimpan = null
        mengunduh = file.url
        scope.launch {
            try {
                val namaBersih = file.filename
                    .replace(Regex("[^A-Za-z0-9._-]"), "_")
                    .trim('_')
                    .ifEmpty { "berkas.pdf" }
                val dest = File(context.filesDir, "baca/$namaBersih")
                withContext(Dispatchers.IO) {
                    Native.downloadDocument(file.url, dest.absolutePath)
                }
                mengunduh = null
                if (buka) {
                    onOpenReader(dest.absolutePath)
                } else {
                    tersimpan = namaBersih
                }
            } catch (_: Throwable) {
                // Tangkap Error juga (UnsatisfiedLinkError dsb.) — D-029.
                mengunduh = null
                galatUnduh = true
            }
        }
    }

    // Tombol baca hanya untuk PDF — berkas lain (docx dsb.) tetap bisa
    // diunduh lewat baris berkas, tanpa membuka pembaca yang pasti gagal.
    val berkasBaca = detail.files.firstOrNull { it.main && it.isReadable }
        ?: detail.files.firstOrNull { it.isReadable }

    LazyColumn(
        modifier = modifier,
        contentPadding = PaddingValues(16.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        item(key = "title") {
            Text(
                text = detail.title,
                style = MaterialTheme.typography.headlineSmall,
            )
            val penulis = detail.authors.joinToString(", ") {
                listOf(it.family, it.given).filter { n -> n.isNotBlank() }.joinToString(", ")
            }
            if (penulis.isNotBlank()) {
                Text(
                    text = penulis,
                    style = MaterialTheme.typography.titleMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = Modifier.padding(top = 4.dp),
                )
            }
        }

        item(key = "meta") {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                if (detail.date.isNotBlank()) {
                    MetaRow(
                        icon = Sym.Schedule,
                        label = stringResource(R.string.detail_date),
                        value = detail.date,
                    )
                }
                if (detail.department.isNotBlank()) {
                    MetaRow(
                        icon = Sym.School,
                        label = stringResource(R.string.detail_department),
                        value = detail.department,
                    )
                }
                if (detail.subjects.isNotEmpty()) {
                    MetaRow(
                        icon = Sym.Category,
                        label = stringResource(R.string.detail_subject),
                        value = detail.subjects.joinToString(", "),
                    )
                }
            }
        }

        if (detail.abstrak.isNotBlank()) {
            item(key = "abstract") {
                HorizontalDivider()
                SectionHeader(title = stringResource(R.string.detail_summary))
                Text(
                    text = Core.summarizeAbstract(detail.abstrak),
                    style = MaterialTheme.typography.bodyMedium,
                )
                Text(
                    text = stringResource(R.string.detail_summary_note),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                SectionHeader(title = stringResource(R.string.detail_abstract))
                Text(
                    text = detail.abstrak,
                    style = MaterialTheme.typography.bodyMedium,
                )
            }
        }

        item(key = "files") {
            HorizontalDivider()
            SectionHeader(title = stringResource(R.string.detail_files))
            if (detail.files.isEmpty()) {
                Text(
                    text = stringResource(R.string.detail_no_files),
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            } else {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    detail.files.forEach { file ->
                        FileRow(
                            file = file,
                            busy = mengunduh == file.url,
                            onDownload = { unduh(file, buka = false) },
                        )
                    }
                    if (galatUnduh) {
                        Text(
                            text = stringResource(R.string.detail_download_failed),
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.error,
                        )
                    }
                    tersimpan?.let { nama ->
                        Text(
                            text = stringResource(R.string.detail_saved, nama),
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.primary,
                        )
                    }
                }
            }
        }

        item(key = "actions") {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                val readable = berkasBaca
                if (readable != null) {
                    Button(
                        onClick = { unduh(readable, buka = true) },
                        enabled = mengunduh == null,
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Text(
                            text = if (mengunduh != null) {
                                stringResource(R.string.reader_downloading)
                            } else {
                                stringResource(R.string.detail_read_button)
                            },
                        )
                    }
                }
                OutlinedButton(
                    onClick = {
                        val authors = detail.authors.map { author ->
                            listOf(author.family, author.given)
                                .filter(String::isNotBlank)
                                .joinToString(", ")
                        }
                        val bibtex = Core.citeBibtex(
                            detail.id,
                            detail.title,
                            authors,
                            detail.date,
                        )
                        val clipboard = context.getSystemService(Context.CLIPBOARD_SERVICE)
                            as ClipboardManager
                        clipboard.setPrimaryClip(ClipData.newPlainText("BibTeX", bibtex))
                        sitasiDisalin = true
                    },
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text(stringResource(R.string.detail_cite_button))
                }
                if (sitasiDisalin) {
                    Text(
                        text = stringResource(R.string.detail_cite_copied),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.primary,
                    )
                }
                Text(
                    text = stringResource(R.string.detail_cite_note),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        }
    }
}

private val FileRef.isReadable: Boolean
    get() = mime.contains("pdf", ignoreCase = true) ||
        mime.contains("epub", ignoreCase = true) ||
        filename.endsWith(".pdf", ignoreCase = true) ||
        filename.endsWith(".epub", ignoreCase = true)

@Composable
private fun FileRow(
    file: FileRef,
    busy: Boolean,
    onDownload: () -> Unit,
) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Icon(
            imageVector = Sym.PictureAsPdf,
            contentDescription = null,
            tint = MaterialTheme.colorScheme.primary,
        )
        Column(modifier = Modifier.weight(1f)) {
            Text(
                text = file.filename,
                style = MaterialTheme.typography.bodyMedium,
                maxLines = 1,
                overflow = androidx.compose.ui.text.style.TextOverflow.Ellipsis,
            )
            if (file.format.isNotBlank()) {
                Text(
                    text = file.format,
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        }
        androidx.compose.material3.TextButton(onClick = onDownload, enabled = !busy) {
            Text(
                text = if (busy) {
                    stringResource(R.string.reader_downloading)
                } else {
                    stringResource(R.string.detail_download_button)
                },
                style = MaterialTheme.typography.labelLarge,
            )
        }
    }
}

@Composable
private fun MetaRow(icon: ImageVector, label: String, value: String) {
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Icon(
            imageVector = icon,
            contentDescription = null,
            tint = MaterialTheme.colorScheme.primary,
        )
        Column {
            Text(
                text = label,
                style = MaterialTheme.typography.labelMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            Text(
                text = value,
                style = MaterialTheme.typography.bodyMedium.tabularNumbers(),
            )
        }
        Spacer(modifier = Modifier.width(4.dp))
    }
}
