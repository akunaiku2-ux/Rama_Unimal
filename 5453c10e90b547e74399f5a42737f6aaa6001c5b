package app.ramaunimal.mobile.ui.browse

import androidx.activity.compose.BackHandler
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
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.ramaunimal.core.bridge.RamaCore
import app.ramaunimal.core.designsystem.icon.Sym
import app.ramaunimal.core.designsystem.theme.tabularNumbers
import app.ramaunimal.mobile.R
import app.ramaunimal.mobile.data.BrowseCategory
import app.ramaunimal.mobile.ui.components.EmptyState
import app.ramaunimal.mobile.ui.components.ErrorBox
import app.ramaunimal.mobile.ui.components.ItemRow
import app.ramaunimal.mobile.ui.components.LoadState
import app.ramaunimal.mobile.ui.components.LoadingBox
import app.ramaunimal.mobile.ui.components.muatDenganUlang
import uniffi.rama.BrowseItem
import uniffi.rama.CategoryEntry

/**
 * Tab Jelajah — tiga tingkat dengan **data nyata** inti Rust:
 * kategori → entri indeks → (divisi: tahun) → daftar karya.
 * Setiap tingkat punya pemuatan sendiri; galat jaringan menjadi
 * [LoadState.Err] + tombol coba lagi (tanpa force close, D-029).
 * Tombol kembali sistem menguras tingkat internal lebih dulu.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun BrowseRoute(
    onOpenDetail: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    var categoryKey by rememberSaveable { mutableStateOf<String?>(null) }
    var entryUrl by rememberSaveable { mutableStateOf<String?>(null) }
    var entryLabel by rememberSaveable { mutableStateOf<String?>(null) }
    var subUrl by rememberSaveable { mutableStateOf<String?>(null) }
    var subLabel by rememberSaveable { mutableStateOf<String?>(null) }
    val category = BrowseCategory.entries.firstOrNull { it.key == categoryKey }

    BackHandler(enabled = category != null) {
        when {
            subUrl != null -> {
                subUrl = null
                subLabel = null
            }

            entryUrl != null -> {
                entryUrl = null
                entryLabel = null
            }

            else -> {
                categoryKey = null
            }
        }
    }

    val urlItem = subUrl ?: entryUrl
    when {
        category == null -> {
            CategoryList(
                modifier = modifier,
                onPick = { categoryKey = it.key },
            )
        }

        entryUrl == null -> {
            EntryLevel(
                category = category,
                modifier = modifier,
                onBack = { categoryKey = null },
                onPick = { entry ->
                    entryUrl = entry.url
                    entryLabel = entry.label
                },
            )
        }

        category == BrowseCategory.Divisions && subUrl == null -> {
            SubLevel(
                entryLabel = entryLabel ?: "",
                entryUrl = entryUrl ?: "",
                modifier = modifier,
                onBack = {
                    entryUrl = null
                    entryLabel = null
                },
                onPick = { sub ->
                    subUrl = sub.url
                    subLabel = sub.label
                },
            )
        }

        else -> {
            ItemLevel(
                title = subLabel ?: entryLabel ?: "",
                pageUrl = urlItem ?: "",
                modifier = modifier,
                onBack = {
                    if (subUrl != null) {
                        subUrl = null
                        subLabel = null
                    } else {
                        entryUrl = null
                        entryLabel = null
                    }
                },
                onOpenDetail = onOpenDetail,
            )
        }
    }
}

private fun BrowseCategory.ffiKey(): String =
    when (this) {
        BrowseCategory.Years -> "year"
        BrowseCategory.Subjects -> "subjects"
        BrowseCategory.Divisions -> "divisions"
        BrowseCategory.Authors -> "creators"
    }

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun CategoryList(
    onPick: (BrowseCategory) -> Unit,
    modifier: Modifier = Modifier,
) {
    Scaffold(
        contentWindowInsets = WindowInsets(0.dp, 0.dp, 0.dp, 0.dp),
        modifier = modifier.fillMaxSize(),
        topBar = { TopAppBar(title = { Text(stringResource(R.string.browse_title)) }) },
    ) { innerPadding ->
        val rows =
            listOf(
                Triple(BrowseCategory.Years, Sym.Schedule, R.string.browse_years),
                Triple(BrowseCategory.Subjects, Sym.Category, R.string.browse_subjects),
                Triple(BrowseCategory.Divisions, Sym.School, R.string.browse_divisions),
                Triple(BrowseCategory.Authors, Sym.Groups, R.string.browse_authors),
            )
        LazyColumn(
            modifier =
                Modifier
                    .fillMaxSize()
                    .padding(innerPadding),
            contentPadding = PaddingValues(vertical = 8.dp),
        ) {
            items(rows, key = { it.first.key }) { (cat, icon, labelRes) ->
                NavigationRow(
                    icon = icon,
                    title = stringResource(labelRes),
                    onClick = { onPick(cat) },
                )
            }
        }
    }
}

/** Tingkat entri: memuat indeks kategori dari server. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun EntryLevel(
    category: BrowseCategory,
    onBack: () -> Unit,
    onPick: (CategoryEntry) -> Unit,
    modifier: Modifier = Modifier,
) {
    val titleRes =
        when (category) {
            BrowseCategory.Years -> R.string.browse_years
            BrowseCategory.Subjects -> R.string.browse_subjects
            BrowseCategory.Divisions -> R.string.browse_divisions
            BrowseCategory.Authors -> R.string.browse_authors
        }
    var state by remember { mutableStateOf<LoadState<List<CategoryEntry>>>(LoadState.Loading) }
    var muatUlang by remember { mutableIntStateOf(0) }

    LaunchedEffect(category.key, muatUlang) {
        state = LoadState.Loading
        state =
            try {
                LoadState.Ok(muatDenganUlang { RamaCore.browseIndex(category.ffiKey()) })
            } catch (e: kotlinx.coroutines.CancellationException) {
                throw e
            } catch (e: Exception) {
                LoadState.Err(e.message.orEmpty())
            }
    }

    Scaffold(
        contentWindowInsets = WindowInsets(0.dp, 0.dp, 0.dp, 0.dp),
        modifier = modifier.fillMaxSize(),
        topBar = {
            TopAppBar(
                title = { Text(stringResource(titleRes)) },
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
        val contentModifier =
            Modifier
                .fillMaxSize()
                .padding(innerPadding)
        when (val s = state) {
            is LoadState.Loading -> {
                LoadingBox(modifier = contentModifier)
            }

            is LoadState.Err -> {
                ErrorBox(
                    message = s.message.ifBlank { stringResource(R.string.load_error) },
                    onRetry = { muatUlang++ },
                    modifier = contentModifier,
                )
            }

            is LoadState.Ok -> {
                if (s.data.isEmpty()) {
                    EmptyState(
                        icon = Sym.Schedule,
                        title = stringResource(R.string.browse_empty),
                        description = stringResource(R.string.browse_empty_text),
                        modifier = contentModifier,
                    )
                } else {
                    LazyColumn(
                        modifier = contentModifier,
                        contentPadding = PaddingValues(vertical = 8.dp),
                    ) {
                        items(s.data, key = { it.url }) { entry ->
                            NavigationRow(
                                icon = null,
                                title = entry.label,
                                trailing =
                                    if (entry.count > 0u) {
                                        stringResource(R.string.browse_entry_count, entry.count.toInt())
                                    } else {
                                        null
                                    },
                                onClick = { onPick(entry) },
                            )
                        }
                    }
                }
            }
        }
    }
}

/** Tingkat tahun (khusus divisi): memuat daftar tahun dari hub divisi. */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun SubLevel(
    entryLabel: String,
    entryUrl: String,
    onBack: () -> Unit,
    onPick: (CategoryEntry) -> Unit,
    modifier: Modifier = Modifier,
) {
    var state by remember { mutableStateOf<LoadState<List<CategoryEntry>>>(LoadState.Loading) }
    var muatUlang by remember { mutableIntStateOf(0) }

    LaunchedEffect(entryUrl, muatUlang) {
        state = LoadState.Loading
        state =
            try {
                LoadState.Ok(muatDenganUlang { RamaCore.browseDivisionYears(entryUrl) })
            } catch (e: kotlinx.coroutines.CancellationException) {
                throw e
            } catch (e: Exception) {
                LoadState.Err(e.message.orEmpty())
            }
    }

    Scaffold(
        contentWindowInsets = WindowInsets(0.dp, 0.dp, 0.dp, 0.dp),
        modifier = modifier.fillMaxSize(),
        topBar = {
            TopAppBar(
                title = {
                    Text(
                        text = entryLabel,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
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
        val contentModifier =
            Modifier
                .fillMaxSize()
                .padding(innerPadding)
        when (val s = state) {
            is LoadState.Loading -> {
                LoadingBox(modifier = contentModifier)
            }

            is LoadState.Err -> {
                ErrorBox(
                    message = s.message.ifBlank { stringResource(R.string.load_error) },
                    onRetry = { muatUlang++ },
                    modifier = contentModifier,
                )
            }

            is LoadState.Ok -> {
                if (s.data.isEmpty()) {
                    EmptyState(
                        icon = Sym.Schedule,
                        title = stringResource(R.string.browse_empty),
                        description = stringResource(R.string.browse_empty_text),
                        modifier = contentModifier,
                    )
                } else {
                    LazyColumn(
                        modifier = contentModifier,
                        contentPadding = PaddingValues(vertical = 8.dp),
                    ) {
                        items(s.data, key = { it.url }) { tahun ->
                            NavigationRow(
                                icon = null,
                                title = tahun.label,
                                onClick = { onPick(tahun) },
                            )
                        }
                    }
                }
            }
        }
    }
}

/** Tingkat karya: memuat daftar item halaman view (dengan fallback RSS). */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun ItemLevel(
    title: String,
    pageUrl: String,
    onBack: () -> Unit,
    onOpenDetail: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    var state by remember { mutableStateOf<LoadState<List<BrowseItem>>>(LoadState.Loading) }
    var muatUlang by remember { mutableIntStateOf(0) }

    LaunchedEffect(pageUrl, muatUlang) {
        state = LoadState.Loading
        state =
            try {
                LoadState.Ok(muatDenganUlang { RamaCore.browseList(pageUrl, 200u) })
            } catch (e: kotlinx.coroutines.CancellationException) {
                throw e
            } catch (e: Exception) {
                LoadState.Err(e.message.orEmpty())
            }
    }

    Scaffold(
        contentWindowInsets = WindowInsets(0.dp, 0.dp, 0.dp, 0.dp),
        modifier = modifier.fillMaxSize(),
        topBar = {
            TopAppBar(
                title = {
                    Text(
                        text = title,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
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
        val contentModifier =
            Modifier
                .fillMaxSize()
                .padding(innerPadding)
        when (val s = state) {
            is LoadState.Loading -> {
                LoadingBox(modifier = contentModifier)
            }

            is LoadState.Err -> {
                ErrorBox(
                    message = s.message.ifBlank { stringResource(R.string.load_error) },
                    onRetry = { muatUlang++ },
                    modifier = contentModifier,
                )
            }

            is LoadState.Ok -> {
                if (s.data.isEmpty()) {
                    EmptyState(
                        icon = Sym.Schedule,
                        title = stringResource(R.string.browse_empty),
                        description = stringResource(R.string.browse_empty_text),
                        modifier = contentModifier,
                    )
                } else {
                    LazyColumn(
                        modifier = contentModifier,
                        contentPadding = PaddingValues(vertical = 8.dp),
                    ) {
                        items(s.data, key = { it.id }) { item ->
                            ItemRow(item = item, onClick = { onOpenDetail(item.id) })
                        }
                    }
                }
            }
        }
    }
}

/** Baris navigasi generik: ikon opsional, judul, panah, teks ekor opsional. */
@Composable
private fun NavigationRow(
    icon: ImageVector?,
    title: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    trailing: String? = null,
) {
    Row(
        modifier =
            modifier
                .fillMaxWidth()
                .clickable(onClick = onClick)
                .padding(horizontal = 16.dp, vertical = 14.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        if (icon != null) {
            Icon(
                imageVector = icon,
                contentDescription = null,
                tint = MaterialTheme.colorScheme.primary,
            )
        }
        Text(
            text = title,
            style = MaterialTheme.typography.bodyLarge,
            modifier = Modifier.weight(1f),
            maxLines = 2,
            overflow = TextOverflow.Ellipsis,
        )
        if (trailing != null) {
            Text(
                text = trailing,
                style = MaterialTheme.typography.labelLarge.tabularNumbers(),
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
        Icon(
            imageVector = Sym.ChevronRight,
            contentDescription = null,
            tint = MaterialTheme.colorScheme.onSurfaceVariant,
        )
    }
}
