package app.ramaunimal.mobile.ui.library

import android.provider.OpenableColumns
import android.text.format.DateUtils
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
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
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.ramaunimal.core.designsystem.icon.Sym
import app.ramaunimal.mobile.R
import app.ramaunimal.mobile.library.LibraryStore
import app.ramaunimal.mobile.ui.components.EmptyState
import java.io.File
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/**
 * Tab Tersimpan — daftar PDF/EPUB yang diunduh atau diimpor ke folder baca aplikasi
 * (dari layar detail). Ketuk untuk membaca; tombol hapus membuang berkas
 * (bisa diunduh ulang dari detail). Folder kosong → status kosong jujur.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun LibraryRoute(
    onOpenReader: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var berkas by remember { mutableStateOf<List<File>>(emptyList()) }
    var muatUlang by remember { mutableIntStateOf(0) }
    var akanHapus by remember { mutableStateOf<File?>(null) }
    val snackbar = remember { SnackbarHostState() }
    val pesanImporGagal = stringResource(R.string.library_import_failed)
    val launcher = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        if (uri != null) {
            scope.launch {
                try {
                    val name = context.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)
                        ?.use { cursor ->
                            if (cursor.moveToFirst()) cursor.getString(0) else null
                        } ?: "dokumen"
                    val saved = withContext(Dispatchers.IO) {
                        context.contentResolver.openInputStream(uri).use { input ->
                            requireNotNull(input)
                            LibraryStore.importDocument(input, name, LibraryStore.folder(context.filesDir))
                        }
                    }
                    muatUlang++
                    onOpenReader(saved.absolutePath)
                } catch (_: Throwable) {
                    snackbar.showSnackbar(pesanImporGagal)
                }
            }
        }
    }

    LaunchedEffect(muatUlang) {
        berkas = withContext(Dispatchers.IO) {
            LibraryStore.daftarBerkas(LibraryStore.folder(context.filesDir))
        }
    }

    Scaffold(
        contentWindowInsets = WindowInsets(0.dp, 0.dp, 0.dp, 0.dp),
        modifier = modifier.fillMaxSize(),
        topBar = {
            TopAppBar(
                title = { Text(stringResource(R.string.tab_library)) },
                actions = {
                    TextButton(onClick = { launcher.launch(arrayOf("application/pdf", "application/epub+zip")) }) {
                        Text(stringResource(R.string.library_import))
                    }
                },
            )
        },
        snackbarHost = { SnackbarHost(snackbar) },
    ) { innerPadding ->
        val contentModifier = Modifier
            .fillMaxSize()
            .padding(innerPadding)
        if (berkas.isEmpty()) {
            EmptyState(
                icon = Sym.Bookmark,
                title = stringResource(R.string.library_empty_title),
                description = stringResource(R.string.library_empty_text),
                modifier = contentModifier,
            )
        } else {
            LazyColumn(
                modifier = contentModifier,
                contentPadding = PaddingValues(vertical = 8.dp),
            ) {
                items(berkas, key = { it.absolutePath }) { file ->
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clickable { onOpenReader(file.absolutePath) }
                            .padding(horizontal = 16.dp, vertical = 12.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(12.dp),
                    ) {
                        Icon(
                            imageVector = Sym.PictureAsPdf,
                            contentDescription = null,
                            tint = MaterialTheme.colorScheme.primary,
                        )
                        Column(modifier = Modifier.weight(1f)) {
                            Text(
                                text = file.name,
                                style = MaterialTheme.typography.bodyLarge,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                            Text(
                                text = stringResource(
                                    R.string.library_meta,
                                    file.length() / 1024L,
                                    DateUtils.formatDateTime(
                                        context,
                                        file.lastModified(),
                                        DateUtils.FORMAT_SHOW_DATE,
                                    ),
                                ),
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                        IconButton(onClick = { akanHapus = file }) {
                            Icon(
                                imageVector = Sym.Delete,
                                contentDescription = stringResource(R.string.library_delete),
                            )
                        }
                    }
                }
            }
        }

        akanHapus?.let { file ->
            AlertDialog(
                onDismissRequest = { akanHapus = null },
                title = { Text(stringResource(R.string.library_delete)) },
                text = { Text(stringResource(R.string.library_delete_question, file.name)) },
                confirmButton = {
                    TextButton(
                        onClick = {
                            akanHapus = null
                            scope.launch {
                                withContext(Dispatchers.IO) { LibraryStore.hapus(file) }
                                muatUlang++
                            }
                        },
                    ) {
                        Text(stringResource(R.string.library_delete))
                    }
                },
                dismissButton = {
                    TextButton(onClick = { akanHapus = null }) {
                        Text(stringResource(R.string.action_cancel))
                    }
                },
            )
        }
    }
}
