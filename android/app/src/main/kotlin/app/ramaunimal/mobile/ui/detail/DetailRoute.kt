package app.ramaunimal.mobile.ui.detail

import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.material3.Button
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.ramaunimal.core.designsystem.icon.Sym
import app.ramaunimal.core.designsystem.theme.tabularNumbers
import app.ramaunimal.mobile.R
import app.ramaunimal.mobile.data.FixtureItem
import app.ramaunimal.mobile.data.Fixtures
import app.ramaunimal.mobile.ui.components.SectionHeader

/**
 * Layar detail karya — struktur mengikuti temuan inspeksi F1 pada halaman
 * item (judul, penulis, metadata, abstrak, label akses berkas). Tombol unduh
 * dan kutip dinonaktifkan: pengunduhan nyata menunggu inti jaringan (F3+);
 * tombol "Baca PDF" membuka pembaca F5 ([onOpenReader]).
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun DetailRoute(
    itemId: String,
    onBack: () -> Unit,
    onOpenReader: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val item = Fixtures.byId(itemId)
    Scaffold(
        contentWindowInsets = WindowInsets(0.dp, 0.dp, 0.dp, 0.dp),
        modifier = modifier.fillMaxSize(),
        topBar = {
            TopAppBar(
                title = { Text(stringResource(R.string.detail_title)) },
                navigationIcon = {
                    androidx.compose.material3.IconButton(onClick = onBack) {
                        Icon(
                            imageVector = Sym.ArrowBack,
                            contentDescription = stringResource(R.string.action_back),
                        )
                    }
                },
            )
        },
    ) { innerPadding ->
        if (item == null) {
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(innerPadding)
                    .padding(24.dp),
                verticalArrangement = Arrangement.Center,
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                Text(
                    text = stringResource(R.string.detail_not_found),
                    style = MaterialTheme.typography.bodyLarge,
                )
            }
            return@Scaffold
        }
        DetailContent(
            item = item,
            onOpenReader = onOpenReader,
            modifier = Modifier
                .fillMaxSize()
                .padding(innerPadding),
        )
    }
}

@Composable
private fun DetailContent(
    item: FixtureItem,
    onOpenReader: () -> Unit,
    modifier: Modifier = Modifier,
) {
    LazyColumn(
        modifier = modifier,
        contentPadding = PaddingValues(16.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        item(key = "title") {
            Text(
                text = item.title,
                style = MaterialTheme.typography.headlineSmall,
            )
            Text(
                text = item.authors.joinToString(", "),
                style = MaterialTheme.typography.titleMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.padding(top = 4.dp),
            )
        }

        item(key = "meta") {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                MetaRow(
                    icon = Sym.Schedule,
                    label = stringResource(R.string.detail_year),
                    value = item.year.toString(),
                )
                MetaRow(
                    icon = Sym.Category,
                    label = stringResource(R.string.detail_subject),
                    value = item.subject,
                )
                MetaRow(
                    icon = Sym.School,
                    label = stringResource(R.string.detail_division),
                    value = item.division,
                )
                MetaRow(
                    icon = if (item.openAccess) Sym.LockOpen else Sym.Lock,
                    label = stringResource(R.string.detail_access),
                    value = stringResource(
                        if (item.openAccess) R.string.detail_access_open
                        else R.string.detail_access_restricted,
                    ),
                )
                MetaRow(
                    icon = Sym.Download,
                    label = stringResource(R.string.detail_downloads),
                    value = item.downloads.toString(),
                )
            }
        }

        item(key = "abstract") {
            HorizontalDivider()
            SectionHeader(title = stringResource(R.string.detail_abstract))
            Text(
                text = item.abstract,
                style = MaterialTheme.typography.bodyMedium,
            )
        }

        item(key = "actions") {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Button(
                    onClick = onOpenReader,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text(stringResource(R.string.detail_read_button))
                }
                Button(
                    onClick = {},
                    enabled = false,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text(stringResource(R.string.detail_download_button))
                }
                Text(
                    text = stringResource(R.string.detail_download_note),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                OutlinedButton(
                    onClick = {},
                    enabled = false,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text(stringResource(R.string.detail_cite_button))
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
