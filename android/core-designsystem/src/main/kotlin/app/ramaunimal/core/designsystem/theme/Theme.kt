package app.ramaunimal.core.designsystem.theme

import android.os.Build
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.MotionScheme
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.platform.LocalContext

/**
 * Gaya tema aplikasi.
 *
 * - [System]: mengikuti tema sistem (Light / Dark).
 * - [Dusk]: permukaan gelap hangat dengan aksen keemasan.
 * - [Oled]: permukaan hitam murni (#000000) untuk layar AMOLED.
 */
enum class ThemeStyle {
    System,
    Light,
    Dark,
    Dusk,
    Oled,
}

/** `true` bila pengguna memilih mematikan atau mengurangi animasi. */
val LocalReduceMotion = staticCompositionLocalOf { false }

/**
 * Tema Material 3 Expressive milik aplikasi.
 *
 * @param style gaya tema tonal.
 * @param dynamicColor gunakan Material You (warna dinamis Android 12+) bila tersedia.
 * @param reduceMotion ganti skema gerak dengan skema sesaat (tanpa animasi).
 */
@Composable
fun RamaTheme(
    style: ThemeStyle = ThemeStyle.System,
    dynamicColor: Boolean = false,
    reduceMotion: Boolean = false,
    content: @Composable () -> Unit,
) {
    val dark: Boolean = when (style) {
        ThemeStyle.System -> isSystemInDarkTheme()
        ThemeStyle.Light -> false
        ThemeStyle.Dark, ThemeStyle.Dusk, ThemeStyle.Oled -> true
    }
    val context = LocalContext.current
    val colorScheme = when {
        dynamicColor && Build.VERSION.SDK_INT >= Build.VERSION_CODES.S ->
            if (dark) dynamicDarkColorScheme(context) else dynamicLightColorScheme(context)

        style == ThemeStyle.Dusk -> DuskColorScheme
        style == ThemeStyle.Oled -> OledColorScheme
        dark -> DarkColorScheme
        else -> LightColorScheme
    }

    androidx.compose.runtime.CompositionLocalProvider(LocalReduceMotion provides reduceMotion) {
        MaterialTheme(
            colorScheme = colorScheme,
            motionScheme = if (reduceMotion) ReducedMotionScheme else MotionScheme.expressive(),
            typography = RamaTypography,
            content = content,
        )
    }
}
