package app.ramaunimal.mobile.ui.components

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import app.ramaunimal.mobile.R
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.delay

/**
 * Hasil pemuatan data jaringan: memuat / berhasil / gagal.
 * Kegagalan selalu menjadi [Err] — tidak pernah exception ke atas
 * (tanpa force close, D-029).
 */
sealed interface LoadState<out T> {
    data object Loading : LoadState<Nothing>

    data class Ok<T>(
        val data: T,
    ) : LoadState<T>

    data class Err(
        val message: String,
    ) : LoadState<Nothing>
}

/**
 * Jalankan [block] sampai [percobaan] kali dengan jeda750 ms lalu1500 ms
 * antar percobaan. Gangguan sesaat Wi-Fi tak langsung menjadi layar galat;
 * setelah semua percobaan habis, galat terakhir diteruskan ke atas (D-032).
 */
suspend fun <T> muatDenganUlang(
    percobaan: Int = 3,
    block: suspend () -> T,
): T {
    var jeda = 750L
    var percobaanKe = 1
    while (true) {
        try {
            return block()
        } catch (e: CancellationException) {
            // Batal navigasi bukan kegagalan muat — jangan diulang.
            throw e
        } catch (e: Exception) {
            if (percobaanKe >= percobaan) throw e
            percobaanKe++
        }
        delay(jeda)
        jeda *= 2
    }
}

/** Kotak tengah berisi indikator pemuatan. */
@Composable
fun LoadingBox(modifier: Modifier = Modifier) {
    Box(
        modifier = modifier.fillMaxSize(),
        contentAlignment = Alignment.Center,
    ) {
        CircularProgressIndicator()
    }
}

/**
 * Kotak tengah berisi pesan galat + tombol coba lagi.
 * [message] teks aman untuk pengguna (bukan detail teknis).
 */
@Composable
fun ErrorBox(
    message: String,
    onRetry: (() -> Unit)? = null,
    modifier: Modifier = Modifier,
) {
    Column(
        modifier =
            modifier
                .fillMaxSize()
                .padding(24.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp, Alignment.CenterVertically),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Text(
            text = message,
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.error,
            textAlign = TextAlign.Center,
        )
        if (onRetry != null) {
            TextButton(onClick = onRetry) {
                Text(stringResource(R.string.load_retry))
            }
        }
    }
}
