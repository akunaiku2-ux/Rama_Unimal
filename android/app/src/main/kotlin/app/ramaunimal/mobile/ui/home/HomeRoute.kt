package app.ramaunimal.mobile.ui.home

import androidx.compose.foundation.layout.WindowInsets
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
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.ramaunimal.core.designsystem.icon.Sym
import app.ramaunimal.core.designsystem.theme.emphasizedNumbers
import app.ramaunimal.core.designsystem.theme.tabularNumbers
import app.ramaunimal.mobile.R
import app.ramaunimal.mobile.data.Fixtures
import app.ramaunimal.mobile.ui.components.AuthorRow
import app.ramaunimal.mobile.ui.components.ItemRow
import app.ramaunimal.mobile.ui.components.SectionHeader

/**
 * Tab Beranda — meniru susunan bagian beranda RAMA dari temuan inspeksi F1
 * (Koleksi Terbaru, Terpopuler, Penulis Teratas) dengan data dummy F2.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun HomeRoute(
    onOpenSearch: () -> Unit,
    onOpenSettings: () -> Unit,
    onOpenDetail: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    Scaffold(
        contentWindowInsets = WindowInsets(0.dp, 0.dp, 0.dp, 0.dp),
        modifier = modifier.fillMaxSize(),
        topBar = {
            TopAppBar(
                title = { Text(stringResource(R.string.app_name)) },
                actions = {
                    IconButton(onClick = onOpenSearch) {
                        Icon(
                            imageVector = Sym.Search,
                            contentDescription = stringResource(R.string.action_search),
                        )
                    }
                    IconButton(onClick = onOpenSettings) {
                        Icon(
                            imageVector = Sym.Settings,
                            contentDescription = stringResource(R.string.action_settings),
                        )
                    }
                },
            )
        },
    ) { innerPadding ->
        LazyColumn(
            modifier = Modifier
                .fillMaxSize()
                .padding(innerPadding),
            contentPadding = PaddingValues(vertical = 8.dp),
        ) {
            item(key = "latest-header") {
                SectionHeader(
                    title = stringResource(R.string.home_latest),
                    modifier = Modifier.padding(horizontal = 16.dp),
                )
            }
            items(Fixtures.latest(), key = { it.id }) { item ->
                ItemRow(item = item, onClick = { onOpenDetail(item.id) })
            }

            item(key = "downloads-header") {
                SectionHeader(
                    title = stringResource(R.string.home_top_downloads),
                    modifier = Modifier.padding(horizontal = 16.dp),
                )
            }
            items(Fixtures.topDownloaded(), key = { "dl-${it.id}" }) { item ->
                RankedRow(
                    rankLabel = (Fixtures.topDownloaded().indexOf(item) + 1).toString(),
                    title = item.title,
                    subtitle = item.authors.joinToString(", "),
                    trailing = stringResource(R.string.home_download_count, item.downloads),
                    onClick = { onOpenDetail(item.id) },
                )
            }

            item(key = "authors-header") {
                SectionHeader(
                    title = stringResource(R.string.home_top_authors),
                    modifier = Modifier.padding(horizontal = 16.dp),
                )
            }
            items(Fixtures.topAuthors(), key = { "au-${it.name}" }) { author ->
                AuthorRow(name = author.name, works = author.works)
            }

            item(key = "disclaimer") {
                HorizontalDivider(modifier = Modifier.padding(horizontal = 16.dp, vertical = 8.dp))
                Text(
                    text = stringResource(R.string.home_disclaimer),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = Modifier.padding(horizontal = 16.dp, vertical = 8.dp),
                )
            }
        }
    }
}

/** Baris peringkat untuk bagian Terpopuler. */
@Composable
private fun RankedRow(
    rankLabel: String,
    title: String,
    subtitle: String,
    trailing: String,
    onClick: () -> Unit,
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clickable(onClick = onClick)
            .padding(horizontal = 16.dp, vertical = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text(
            text = rankLabel,
            style = MaterialTheme.typography.titleLarge.emphasizedNumbers(),
            color = MaterialTheme.colorScheme.primary,
        )
        Column(
            modifier = Modifier.weight(1f),
            verticalArrangement = Arrangement.spacedBy(2.dp),
        ) {
            Text(
                text = title,
                style = MaterialTheme.typography.bodyLarge,
                maxLines = 2,
                overflow = androidx.compose.ui.text.style.TextOverflow.Ellipsis,
            )
            Text(
                text = subtitle,
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                maxLines = 1,
                overflow = androidx.compose.ui.text.style.TextOverflow.Ellipsis,
            )
        }
        Text(
            text = trailing,
            style = MaterialTheme.typography.labelMedium.tabularNumbers(),
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
    }
}
