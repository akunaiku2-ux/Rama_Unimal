package app.ramaunimal.mobile.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import app.ramaunimal.core.designsystem.theme.RamaTheme
import app.ramaunimal.core.designsystem.theme.ThemeStyle

/**
 * Akar UI: menahan pengaturan tampilan sesi lalu menerapkan tema dan
 * kerangka aplikasi. Pengaturan belum bertahan setelah proses mati (penyimpanan
 * lokal masuk cakupan fase berikutnya — lihat LIMITATIONS.md).
 */
@Composable
fun AppRoot() {
    var style by rememberSaveable { mutableStateOf(ThemeStyle.System) }
    var dynamicColor by rememberSaveable { mutableStateOf(false) }
    var reduceMotion by rememberSaveable { mutableStateOf(false) }

    RamaTheme(
        style = style,
        dynamicColor = dynamicColor,
        reduceMotion = reduceMotion,
    ) {
        RamaApp(
            settings =
                DisplaySettingsHolder(
                    style = style,
                    dynamicColor = dynamicColor,
                    reduceMotion = reduceMotion,
                ),
            onSettingsChange = { next ->
                style = next.style
                dynamicColor = next.dynamicColor
                reduceMotion = next.reduceMotion
            },
        )
    }
}

/** Pembawa pengaturan tampilan antara [AppRoot] dan layar Pengaturan. */
data class DisplaySettingsHolder(
    val style: ThemeStyle,
    val dynamicColor: Boolean,
    val reduceMotion: Boolean,
)
