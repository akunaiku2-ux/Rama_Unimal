package app.ramaunimal.mobile.ui.search

import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.WindowInsets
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
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.ramaunimal.core.designsystem.icon.Sym
import app.ramaunimal.mobile.R
import app.ramaunimal.mobile.data.SearchField
import app.ramaunimal.mobile.data.searchFixtures
import app.ramaunimal.mobile.ui.components.EmptyState
import app.ramaunimal.mobile.ui.components.ItemRow

/**
 * Layar Pencarian — pencarian dilakukan langsung pada fixture dummy (tanpa
 * jaringan). Bidang penyaring mengikuti field formulir temuan inspeksi F1.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SearchRoute(
    onBack: () -> Unit,
    onOpenDetail: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    var query by rememberSaveable { mutableStateOf("") }
    var fieldKey by rememberSaveable { mutableStateOf(SearchField.All.key) }
    val field = SearchField.entries.firstOrNull { it.key == fieldKey } ?: SearchField.All
    val results = searchFixtures(query = query, field = field)

    Scaffold(
        contentWindowInsets = WindowInsets(0.dp, 0.dp, 0.dp, 0.dp),
        modifier = modifier.fillMaxSize(),
        topBar = {
            TopAppBar(
                title = { Text(stringResource(R.string.search_title)) },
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
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(innerPadding)
                .imePadding(),
        ) {
            OutlinedTextField(
                value = query,
                onValueChange = { query = it },
                label = { Text(stringResource(R.string.search_hint)) },
                singleLine = true,
                leadingIcon = {
                    Icon(imageVector = Sym.Search, contentDescription = null)
                },
                trailingIcon = {
                    if (query.isNotEmpty()) {
                        IconButton(onClick = { query = "" }) {
                            Icon(
                                imageVector = Sym.Close,
                                contentDescription = stringResource(R.string.search_clear),
                            )
                        }
                    }
                },
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp, vertical = 8.dp),
            )

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                SearchField.entries.forEach { option ->
                    FilterChip(
                        selected = option == field,
                        onClick = { fieldKey = option.key },
                        label = {
                            Text(
                                text = stringResource(
                                    when (option) {
                                        SearchField.All -> R.string.search_field_all
                                        SearchField.Title -> R.string.search_field_title
                                        SearchField.Author -> R.string.search_field_author
                                        SearchField.Abstract -> R.string.search_field_abstract
                                    },
                                ),
                            )
                        },
                    )
                }
            }

            when {
                query.isBlank() -> EmptyState(
                    icon = Sym.Search,
                    title = stringResource(R.string.search_empty_title),
                    description = stringResource(R.string.search_empty_text),
                    modifier = Modifier.padding(top = 24.dp),
                )

                results.isEmpty() -> EmptyState(
                    icon = Sym.Search,
                    title = stringResource(R.string.search_no_results_title),
                    description = stringResource(R.string.search_no_results_text),
                    modifier = Modifier.padding(top = 24.dp),
                )

                else -> {
                    Text(
                        text = stringResource(R.string.search_results, results.size),
                        style = MaterialTheme.typography.labelLarge,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.padding(horizontal = 16.dp, vertical = 8.dp),
                    )
                    LazyColumn(
                        modifier = Modifier.fillMaxSize(),
                        contentPadding = PaddingValues(vertical = 4.dp),
                    ) {
                        items(results, key = { it.id }) { item ->
                            ItemRow(item = item, onClick = { onOpenDetail(item.id) })
                        }
                    }
                }
            }
        }
    }
}
