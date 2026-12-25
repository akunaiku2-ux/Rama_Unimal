package app.ramaunimal.mobile.ui.reader

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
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
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.ramaunimal.core.designsystem.icon.Sym
import app.ramaunimal.mobile.R
import app.ramaunimal.mobile.reader.EpubBook
import java.io.File
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun EpubReaderRoute(filePath: String, onBack: () -> Unit, modifier: Modifier = Modifier) {
    var book by remember { mutableStateOf<EpubBook?>(null) }
    var chapterIndex by remember { mutableIntStateOf(0) }
    var error by remember { mutableStateOf(false) }
    val scroll = rememberScrollState()

    LaunchedEffect(filePath) {
        try {
            book = withContext(Dispatchers.IO) { EpubBook.open(File(filePath)) }
        } catch (_: Throwable) {
            error = true
        }
    }
    LaunchedEffect(chapterIndex) { scroll.scrollTo(0) }
    DisposableEffect(Unit) { onDispose { book?.close() } }

    val currentBook = book
    val chapter = currentBook?.chapter(chapterIndex)
    Scaffold(
        contentWindowInsets = WindowInsets(0.dp, 0.dp, 0.dp, 0.dp),
        modifier = modifier.fillMaxSize(),
        topBar = {
            TopAppBar(
                title = {
                    Text(
                        if (currentBook == null) stringResource(R.string.epub_reader_title)
                        else stringResource(R.string.epub_chapter_of, chapterIndex + 1, currentBook.chapterCount),
                    )
                },
                navigationIcon = {
                    IconButton(onClick = onBack) {
                        Icon(Sym.ArrowBack, contentDescription = stringResource(R.string.action_back))
                    }
                },
            )
        },
    ) { padding ->
        Column(
            modifier = Modifier.fillMaxSize().padding(padding).padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            when {
                error -> Text(stringResource(R.string.epub_error), color = MaterialTheme.colorScheme.error)
                chapter == null -> Text(stringResource(R.string.epub_loading))
                else -> {
                    Column(modifier = Modifier.weight(1f).verticalScroll(scroll)) {
                        Text(chapter.title, style = MaterialTheme.typography.headlineSmall)
                        Text(
                            chapter.text,
                            style = MaterialTheme.typography.bodyLarge,
                            modifier = Modifier.padding(top = 16.dp),
                        )
                    }
                    Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                        Button(
                            onClick = { chapterIndex-- },
                            enabled = chapterIndex > 0,
                            modifier = Modifier.weight(1f),
                        ) { Text(stringResource(R.string.reader_prev)) }
                        Button(
                            onClick = { chapterIndex++ },
                            enabled = chapterIndex + 1 < currentBook.chapterCount,
                            modifier = Modifier.weight(1f),
                        ) { Text(stringResource(R.string.reader_next)) }
                    }
                    Text(
                        stringResource(R.string.epub_privacy_note),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
            }
        }
    }
}
