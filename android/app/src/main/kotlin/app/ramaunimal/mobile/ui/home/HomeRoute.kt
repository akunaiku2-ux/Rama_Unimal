package app.ramaunimal.mobile.ui.home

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
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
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
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import app.ramaunimal.core.bridge.RamaCore
import app.ramaunimal.core.designsystem.icon.Sym
import app.ramaunimal.core.designsystem.theme.emphasizedNumbers
import app.ramaunimal.core.designsystem.theme.tabularNumbers
import app.ramaunimal.mobile.R
import app.ramaunimal.mobile.ui.components.AuthorRow
import app.ramaunimal.mobile.ui.components.ErrorBox
import app.ramaunimal.mobile.ui.components.ItemRow
import app.ramaunimal.mobile.ui.components.LoadState
import app.ramaunimal.mobile.ui.components.LoadingBox
import app.ramaunimal.mobile.ui.components.SectionHeader
import app.ramaunimal.mobile.ui.components.muatDenganUlang
import uniffi.rama.HomeFeed
import uniffi.rama.StatLine

/**
 * Tab Beranda — susunan bagian mengikuti temuan inspeksi F1 (Koleksi
 * Terbaru, Terpopuler, Penulis Teratas) dengan **data nyata** dari inti
 * Rust: fragment fplatest + tabel statistik unduhan/penulis.
 * Seluruh kegagalan jaringan menjadi [LoadState.Err] (tanpa force close).
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun HomeRoute(
    onOpenSearch: () -> Unit,
    onOpenSettings: () -> Unit,
    onOpenDetail: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    var feed by remember { mutableStateOf<LoadState<HomeFeed>>(LoadState.Loading) }
    var muatUlang by remember { mutableIntStateOf(0) }

    LaunchedEffect(muatUlang) {
        feed = LoadState.Loading
        feed =
            try {
                LoadState.Ok(muatDenganUlang { RamaCore.browseHome() })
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
        when (val s = feed) {
            is LoadState.Loading -> {
                LoadingBox(
                    modifier =
                        Modifier
                            .fillMaxSize()
                            .padding(innerPadding),
                )
            }

            is LoadState.Err -> {
                ErrorBox(
                    message = s.message.ifBlank { stringResource(R.string.load_error) },
                    onRetry = { muatUlang++ },
                    modifier =
                        Modifier
                            .fillMaxSize()
                            .padding(innerPadding),
                )
            }

            is LoadState.Ok -> {
                HomeContent(
                    feed = s.data,
                    onOpenDetail = onOpenDetail,
                    modifier =
                        Modifier
                            .fillMaxSize()
                            .padding(innerPadding),
                )
            }
        }
    }
}

@Composable
private fun HomeContent(
    feed: HomeFeed,
    onOpenDetail: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    LazyColumn(
        modifier = modifier,
        contentPadding = PaddingValues(vertical = 8.dp),
    ) {
        item(key = "latest-header") {
            SectionHeader(
                title = stringResource(R.string.home_latest),
                modifier = Modifier.padding(horizontal = 16.dp),
            )
        }
        items(feed.latest, key = { it.id }) { item ->
            ItemRow(item = item, onClick = { onOpenDetail(item.id) })
        }

        item(key = "downloads-header") {
            SectionHeader(
                title = stringResource(R.string.home_top_downloads),
                modifier = Modifier.padding(horizontal = 16.dp),
            )
        }
        itemsIndexed(feed.topDownloads, key = { _, s -> "dl-${s.label}" }) { index, stat ->
            RankedRow(
                rankLabel = (index + 1).toString(),
                title = stat.label,
                subtitle = null,
                trailing = stringResource(R.string.home_download_count, stat.count.toInt()),
                onClick = stat.url?.let { url -> { onOpenDetail(idDariUrl(url)) } },
            )
        }

        item(key = "authors-header") {
            SectionHeader(
                title = stringResource(R.string.home_top_authors),
                modifier = Modifier.padding(horizontal = 16.dp),
            )
        }
        items(feed.topAuthors, key = { "au-${it.label}" }) { stat ->
            AuthorRow(name = stat.label, works = stat.count.toInt())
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

/** Nomor eprint dari URL karya (`…/id/eprint/<n>/…` → `<n>`), sejajar
 *  `eprint_id_from_href` pada inti Rust. */
private fun idDariUrl(url: String): String = url.substringAfter("/id/eprint/", "").trim('/').substringBefore('/')

/** Baris peringkat untuk bagian Terpopuler. */
@Composable
private fun RankedRow(
    rankLabel: String,
    title: String,
    subtitle: String?,
    trailing: String,
    onClick: (() -> Unit)?,
) {
    Row(
        modifier =
            Modifier
                .fillMaxWidth()
                .let { if (onClick != null) it.clickable(onClick = onClick) else it }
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
                overflow = TextOverflow.Ellipsis,
            )
            if (subtitle != null) {
                Text(
                    text = subtitle,
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
        Text(
            text = trailing,
            style = MaterialTheme.typography.labelMedium.tabularNumbers(),
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
    }
}
