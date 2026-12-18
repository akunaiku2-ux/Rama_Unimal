package app.ramaunimal.mobile.ui.search

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Button
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.ramaunimal.core.bridge.RamaCore
import app.ramaunimal.core.designsystem.icon.Sym
import app.ramaunimal.mobile.R
import app.ramaunimal.mobile.ui.components.EmptyState
import app.ramaunimal.mobile.ui.components.ErrorBox
import app.ramaunimal.mobile.ui.components.ItemRow
import app.ramaunimal.mobile.ui.components.LoadState
import app.ramaunimal.mobile.ui.components.LoadingBox
import app.ramaunimal.mobile.ui.components.muatDenganUlang
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import uniffi.rama.BrowseItem
import uniffi.rama.SearchPageF

/**
 * Layar Pencarian — pencarian **nyata** pada katalog RAMA lewat inti Rust
 * (debounce 600 ms, 20 hasil/hal, muat-lanjut via `search_offset`).
 * Galat jaringan menjadi [LoadState.Err] + coba lagi (tanpa force close).
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SearchRoute(
    onBack: () -> Unit,
    onOpenDetail: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    var query by rememberSaveable { mutableStateOf("") }
    var state by remember { mutableStateOf<LoadState<SearchPageF>>(LoadState.Loading) }
    var muatUlang by remember { mutableIntStateOf(0) }
    var halamanTambahan by remember { mutableStateOf<List<BrowseItem>>(emptyList()) }
    var berikutnya by remember { mutableStateOf<UInt?>(null) }
    var memuatLanjut by remember { mutableStateOf(false) }
    var galatLanjut by remember { mutableStateOf<String?>(null) }
    val scope = rememberCoroutineScope()

    LaunchedEffect(query, muatUlang) {
        halamanTambahan = emptyList()
        berikutnya = null
        galatLanjut = null
        if (query.isBlank()) {
            return@LaunchedEffect
        }
        state = LoadState.Loading
        delay(600)
        state =
            try {
                val halaman = muatDenganUlang { RamaCore.searchItems(query.trim(), 0u) }
                berikutnya = halaman.nextOffset
                LoadState.Ok(halaman)
            } catch (e: kotlinx.coroutines.CancellationException) {
                throw e
            } catch (e: Exception) {
                LoadState.Err(e.message.orEmpty())
            }
    }

    fun muatLanjut() {
        val offset = berikutnya ?: return
        val kunci = query.trim()
        memuatLanjut = true
        galatLanjut = null
        scope.launch {
            try {
                val halaman = muatDenganUlang { RamaCore.searchItems(kunci, offset) }
                // Kueri berubah di tengah jalan — hasil basi dibuang.
                if (query.trim() == kunci) {
                    halamanTambahan = halamanTambahan + halaman.items
                    berikutnya = halaman.nextOffset
                }
            } catch (e: kotlinx.coroutines.CancellationException) {
                throw e
            } catch (e: Exception) {
                // Gagal muat-lanjut TAMPIL di layar (bukan hilang diam),
                // offset dipertahankan agar bisa dicoba ulang (D-033).
                if (query.trim() == kunci) galatLanjut = e.message.orEmpty()
            } finally {
                memuatLanjut = false
            }
        }
    }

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
            modifier =
                Modifier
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
                modifier =
                    Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 16.dp, vertical = 8.dp),
            )

            val s = state
            when {
                query.isBlank() -> {
                    EmptyState(
                        icon = Sym.Search,
                        title = stringResource(R.string.search_empty_title),
                        description = stringResource(R.string.search_empty_text),
                        modifier = Modifier.padding(top = 24.dp),
                    )
                }

                s is LoadState.Loading -> {
                    LoadingBox(
                        modifier =
                            Modifier
                                .fillMaxSize()
                                .padding(top = 24.dp),
                    )
                }

                s is LoadState.Err -> {
                    ErrorBox(
                        message = s.message.ifBlank { stringResource(R.string.load_error) },
                        onRetry = { muatUlang++ },
                        modifier = Modifier.fillMaxSize(),
                    )
                }

                s is LoadState.Ok -> {
                    val halaman = s.data
                    // distinctBy id: server kadang menindihkan hasil antar
                    // halaman — duplikat membuat key LazyColumn ganda
                    // (potensi force-close) dan baris terulang (D-033).
                    val semua = (halaman.items + halamanTambahan).distinctBy { it.id }
                    if (semua.isEmpty()) {
                        EmptyState(
                            icon = Sym.Search,
                            title = stringResource(R.string.search_no_results_title),
                            description = stringResource(R.string.search_no_results_text),
                            modifier = Modifier.padding(top = 24.dp),
                        )
                    } else {
                        Text(
                            text = stringResource(R.string.search_results, semua.size),
                            style = MaterialTheme.typography.labelLarge,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            modifier = Modifier.padding(horizontal = 16.dp, vertical = 8.dp),
                        )
                        LazyColumn(
                            modifier = Modifier.fillMaxSize(),
                            contentPadding = PaddingValues(vertical = 4.dp),
                        ) {
                            items(semua, key = { it.id }) { item ->
                                ItemRow(item = item, onClick = { onOpenDetail(item.id) })
                            }
                            val errLanjut = galatLanjut
                            if (errLanjut != null) {
                                item(key = "more-error") {
                                    Column(
                                        modifier =
                                            Modifier
                                                .fillMaxWidth()
                                                .padding(horizontal = 16.dp, vertical = 8.dp),
                                        horizontalAlignment = Alignment.CenterHorizontally,
                                    ) {
                                        Text(
                                            text =
                                                stringResource(
                                                    R.string.search_more_failed,
                                                    errLanjut.ifBlank {
                                                        stringResource(R.string.load_error)
                                                    },
                                                ),
                                            color = MaterialTheme.colorScheme.error,
                                            style = MaterialTheme.typography.bodyMedium,
                                        )
                                        TextButton(onClick = { muatLanjut() }) {
                                            Text(stringResource(R.string.load_retry))
                                        }
                                    }
                                }
                            } else if (berikutnya != null) {
                                item(key = "more") {
                                    Row(
                                        modifier =
                                            Modifier
                                                .fillMaxWidth()
                                                .padding(16.dp),
                                        horizontalArrangement = Arrangement.Center,
                                    ) {
                                        Button(
                                            onClick = { muatLanjut() },
                                            enabled = !memuatLanjut,
                                        ) {
                                            Text(stringResource(R.string.search_more))
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
