package app.ramaunimal.mobile.ui.account

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import app.ramaunimal.core.bridge.RamaCore
import app.ramaunimal.core.designsystem.icon.Sym
import app.ramaunimal.mobile.R
import app.ramaunimal.mobile.account.DashboardItem
import app.ramaunimal.mobile.account.LoginModel
import app.ramaunimal.mobile.account.LoginState
import kotlinx.coroutines.launch

/**
 * Tab Akun (F6): login HTTP Basic lewat inti Rust
 * (`RamaCore.loginDashboard`) lalu menampilkan struktur dashboard
 * **baca-saja** (label + href navigasi saja). Tanpa WebView; kata sandi
 * tidak pernah disimpan dan dikosongkan begitu login berhasil.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun AccountRoute(
    onOpenSettings: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val model = remember { LoginModel() }
    val scope = rememberCoroutineScope()

    var username by rememberSaveable { mutableStateOf("") }
    // Kata sandi sengaja TIDAK rememberSaveable: tidak boleh bertahan
    // melewati siklus compose atau tersimpan di saved state.
    var password by remember { mutableStateOf("") }
    var state by remember { mutableStateOf<LoginState>(LoginState.Idle) }

    LaunchedEffect(model) {
        model.onChange = { next -> state = next }
    }

    Scaffold(
        contentWindowInsets = WindowInsets(0.dp, 0.dp, 0.dp, 0.dp),
        modifier = modifier.fillMaxSize(),
        topBar = { TopAppBar(title = { Text(stringResource(R.string.tab_account)) }) },
    ) { innerPadding ->
        Column(
            modifier =
                Modifier
                    .fillMaxSize()
                    .padding(innerPadding)
                    .imePadding()
                    .verticalScroll(rememberScrollState())
                    .padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            val s = state
            if (s is LoginState.Success) {
                DashboardCard(
                    items = s.items,
                    onLogout = {
                        username = ""
                        password = ""
                        model.reset()
                    },
                )
            } else {
                LoginCard(
                    username = username,
                    password = password,
                    busy = s is LoginState.Loading,
                    errorReason = (s as? LoginState.Failed)?.reason,
                    onUsernameChange = {
                        username = it
                        if (model.state is LoginState.Failed) model.reset()
                    },
                    onPasswordChange = {
                        password = it
                        if (model.state is LoginState.Failed) model.reset()
                    },
                    onSubmit = {
                        scope.launch {
                            // Tolak submit ganda: klik kedua saat pemuatan berjalan.
                            if (model.state is LoginState.Loading) return@launch
                            model.loading()
                            try {
                                val hasil = RamaCore.loginDashboard(username, password)
                                if (hasil.ok) {
                                    password = ""
                                    model.succeed(
                                        hasil.links.map { DashboardItem(it.label, it.href) },
                                    )
                                } else {
                                    model.fail(hasil.reason)
                                }
                            } catch (e: kotlinx.coroutines.CancellationException) {
                                throw e
                            } catch (_: LinkageError) {
                                // Tangkap kegagalan pemuatan native library tanpa
                                // menelan pembatalan coroutine atau Error fatal.
                                model.fail("internal")
                            } catch (_: Exception) {
                                model.fail("internal")
                            }
                        }
                    },
                )
            }

            Card(modifier = Modifier.fillMaxWidth()) {
                Column {
                    SettingsRow(
                        title = stringResource(R.string.account_settings_row),
                        onClick = onOpenSettings,
                    )
                    HorizontalDivider()
                    AboutBlock()
                }
            }
        }
    }
}

@Composable
private fun LoginCard(
    username: String,
    password: String,
    busy: Boolean,
    errorReason: String?,
    onUsernameChange: (String) -> Unit,
    onPasswordChange: (String) -> Unit,
    onSubmit: () -> Unit,
) {
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(
            modifier = Modifier.padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Text(
                text = stringResource(R.string.account_login_title),
                style = MaterialTheme.typography.titleMedium,
            )
            OutlinedTextField(
                value = username,
                onValueChange = onUsernameChange,
                label = { Text(stringResource(R.string.account_username)) },
                singleLine = true,
                enabled = !busy,
                modifier = Modifier.fillMaxWidth(),
            )
            OutlinedTextField(
                value = password,
                onValueChange = onPasswordChange,
                label = { Text(stringResource(R.string.account_password)) },
                singleLine = true,
                enabled = !busy,
                visualTransformation = PasswordVisualTransformation(),
                modifier = Modifier.fillMaxWidth(),
            )
            Button(
                onClick = onSubmit,
                modifier = Modifier.fillMaxWidth(),
                enabled = !busy && username.isNotBlank() && password.isNotBlank(),
            ) {
                Text(stringResource(R.string.account_login_button))
            }
            when {
                busy -> {
                    Text(
                        text = stringResource(R.string.account_login_busy),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }

                errorReason != null -> {
                    Text(
                        text = loginErrorText(errorReason),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.error,
                    )
                }
            }
        }
    }
}

@Composable
private fun loginErrorText(reason: String): String =
    when (reason) {
        "auth" -> stringResource(R.string.account_login_error_auth)
        "network" -> stringResource(R.string.account_login_error_network)
        "budget" -> stringResource(R.string.account_login_error_budget)
        else -> stringResource(R.string.account_login_error_internal)
    }

@Composable
private fun DashboardCard(
    items: List<DashboardItem>,
    onLogout: () -> Unit,
) {
    Card(modifier = Modifier.fillMaxWidth()) {
        Column(
            modifier = Modifier.padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Text(
                text = stringResource(R.string.account_dashboard_title),
                style = MaterialTheme.typography.titleMedium,
            )
            Text(
                text = stringResource(R.string.account_dashboard_note),
                style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            items.forEach { item ->
                Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                    Text(
                        text = item.label,
                        style = MaterialTheme.typography.bodyMedium,
                    )
                    Text(
                        text = item.href,
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            }
            Button(
                onClick = onLogout,
                modifier = Modifier.fillMaxWidth(),
            ) {
                Text(stringResource(R.string.account_logout))
            }
        }
    }
}

@Composable
private fun SettingsRow(
    title: String,
    onClick: () -> Unit,
) {
    Row(
        modifier =
            Modifier
                .fillMaxWidth()
                .clickable(onClick = onClick)
                .padding(horizontal = 16.dp, vertical = 16.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        Icon(
            imageVector = Sym.Settings,
            contentDescription = null,
            tint = MaterialTheme.colorScheme.primary,
        )
        Text(
            text = title,
            style = MaterialTheme.typography.bodyLarge,
            modifier = Modifier.weight(1f),
        )
        Icon(
            imageVector = Sym.ChevronRight,
            contentDescription = null,
            tint = MaterialTheme.colorScheme.onSurfaceVariant,
        )
    }
}

@Composable
private fun AboutBlock() {
    Column(
        modifier = Modifier.padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Icon(
                imageVector = Sym.Info,
                contentDescription = null,
                tint = MaterialTheme.colorScheme.primary,
            )
            Spacer(modifier = Modifier.width(12.dp))
            Text(
                text = stringResource(R.string.account_about),
                style = MaterialTheme.typography.titleMedium,
            )
        }
        Text(
            text = stringResource(R.string.core_status),
            style = MaterialTheme.typography.bodyMedium,
        )
        // Versi APK (versionName dari tag rilis) — pengguna perlu bisa
        // memastikan build yang terpasang, bukan hanya versi inti Rust.
        val konteks = LocalContext.current
        val versiAplikasi =
            remember(konteks) {
                runCatching {
                    konteks.packageManager.getPackageInfo(konteks.packageName, 0).versionName ?: "?"
                }.getOrElse { "?" }
            }
        Text(
            text = stringResource(R.string.app_version, versiAplikasi),
            style = MaterialTheme.typography.bodyMedium,
        )
        // Panggilan FFI pertama di layar ini pernah force-close (D-029);
        // gagal-muat kini tampil sebagai teks diagnostik, bukan crash.
        val versi =
            remember {
                runCatching { RamaCore.coreVersion() }
                    .getOrElse { t -> "gagal: ${t.javaClass.simpleName}" }
            }
        Text(
            text = stringResource(R.string.core_version, versi),
            style = MaterialTheme.typography.bodyMedium,
        )
        Text(
            text = stringResource(R.string.account_disclaimer),
            style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
    }
}
