package app.ramaunimal.mobile.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import app.ramaunimal.core.designsystem.theme.RamaTheme
import app.ramaunimal.core.designsystem.theme.ThemeStyle
import app.ramaunimal.mobile.settings.DisplaySettingsStore

/** Akar UI: memuat, menerapkan, dan menyimpan pengaturan tampilan lokal. */
@Composable
fun AppRoot() {
    val context = LocalContext.current
    val store = remember(context) { DisplaySettingsStore(context) }
    var settings by remember(store) { mutableStateOf(store.load()) }

    RamaTheme(
        style = settings.style,
        dynamicColor = settings.dynamicColor,
        reduceMotion = settings.reduceMotion,
    ) {
        RamaApp(
            settings = settings,
            onSettingsChange = { next ->
                settings = next
                store.save(next)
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
