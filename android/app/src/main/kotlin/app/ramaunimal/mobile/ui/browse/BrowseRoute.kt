package app.ramaunimal.mobile.ui.browse

import androidx.compose.foundation.layout.WindowInsets
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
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
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.ramaunimal.core.designsystem.icon.Sym
import app.ramaunimal.core.designsystem.theme.tabularNumbers
import app.ramaunimal.mobile.R
import app.ramaunimal.mobile.data.BrowseCategory
import app.ramaunimal.mobile.data.Fixtures
import app.ramaunimal.mobile.ui.components.ItemRow

/**
 * Tab Jelajah — tiga tingkat statis: kategori → entri → daftar karya.
 * Data dummy F2; penggantian dengan inti Rust terjadi pada F3+.
 * Tombol kembali sistem menguras tingkat internal lebih dulu.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun BrowseRoute(
    onOpenDetail: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    var categoryKey by rememberSaveable { mutableStateOf<String?>(null) }
    var entryLabel by rememberSaveable { mutableStateOf<String?>(null) }
    val category = BrowseCategory.entries.firstOrNull { it.key == categoryKey }

    BackHandler(enabled = category != null) {
        if (entryLabel != null) {
            entryLabel = null
        } else {
            categoryKey = null
        }
    }

    val entry = entryLabel
    when {
        category == null -> CategoryList(
            modifier = modifier,
            onPick = { categoryKey = it.key },
        )

        entry == null -> EntryList(
            category = category,
            modifier = modifier,
            onBack = { categoryKey = null },
            onPick = { entryLabel = it },
        )

        else -> ItemLevel(
            category = category,
            entryLabel = entry,
            modifier = modifier,
            onBack = { entryLabel = null },
            onOpenDetail = onOpenDetail,
        )
    }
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
        val rows = listOf(
            Triple(BrowseCategory.Years, Sym.Schedule, R.string.browse_years),
            Triple(BrowseCategory.Subjects, Sym.Category, R.string.browse_subjects),
            Triple(BrowseCategory.Divisions, Sym.School, R.string.browse_divisions),
            Triple(BrowseCategory.Authors, Sym.Groups, R.string.browse_authors),
        )
        LazyColumn(
            modifier = Modifier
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

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun EntryList(
    category: BrowseCategory,
    onBack: () -> Unit,
    onPick: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    val titleRes = when (category) {
        BrowseCategory.Years -> R.string.browse_years
        BrowseCategory.Subjects -> R.string.browse_subjects
        BrowseCategory.Divisions -> R.string.browse_divisions
        BrowseCategory.Authors -> R.string.browse_authors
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
        val entries = Fixtures.browseEntries(category)
        LazyColumn(
            modifier = Modifier
                .fillMaxSize()
                .padding(innerPadding),
            contentPadding = PaddingValues(vertical = 8.dp),
        ) {
            items(entries, key = { it.label }) { entry ->
                NavigationRow(
                    icon = null,
                    title = entry.label,
                    trailing = stringResource(R.string.browse_entry_count, entry.count),
                    onClick = { onPick(entry.label) },
                )
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun ItemLevel(
    category: BrowseCategory,
    entryLabel: String,
    onBack: () -> Unit,
    onOpenDetail: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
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
        val entryItems = Fixtures.itemsFor(category, entryLabel)
        LazyColumn(
            modifier = Modifier
                .fillMaxSize()
                .padding(innerPadding),
            contentPadding = PaddingValues(vertical = 8.dp),
        ) {
            items(entryItems, key = { it.id }) { item ->
                ItemRow(item = item, onClick = { onOpenDetail(item.id) })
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
        modifier = modifier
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
