package app.ramaunimal.mobile.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Card
import androidx.compose.material3.LinearWavyProgressIndicator
import androidx.compose.material3.LoadingIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import app.ramaunimal.core.bridge.RamaCore
import app.ramaunimal.core.designsystem.theme.tabularNumbers
import app.ramaunimal.mobile.R

/** Isi tab Beranda pada tahap skeleton: membuktikan bahwa inti Rust termuat di APK. */
@Composable
fun HomeRoute(modifier: Modifier = Modifier) {
    var progress by remember { mutableFloatStateOf(0.4f) }
    Column(
        modifier = modifier.padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        Text(text = stringResource(R.string.app_name), style = MaterialTheme.typography.headlineSmall)

        Card(modifier = Modifier.fillMaxWidth()) {
            Column(
                modifier = Modifier.padding(20.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Text(text = stringResource(R.string.core_status), style = MaterialTheme.typography.titleMedium)
                Text(
                    text = stringResource(R.string.core_version, RamaCore.coreVersion()),
                    style = MaterialTheme.typography.bodyMedium.tabularNumbers(),
                )
                LoadingIndicator()
                LinearWavyProgressIndicator(
                    progress = { progress },
                    modifier = Modifier.fillMaxWidth(),
                )
                Button(
                    onClick = { progress = if (progress >= 1f) 0f else progress + 0.2f },
                    shape = ButtonDefaults.shapes(),
                ) {
                    Text(text = "Coba lagi")
                }
            }
        }
    }
}
