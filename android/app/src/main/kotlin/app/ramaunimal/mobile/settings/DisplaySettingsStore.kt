package app.ramaunimal.mobile.settings

import android.content.Context
import app.ramaunimal.core.designsystem.theme.ThemeStyle
import app.ramaunimal.mobile.ui.DisplaySettingsHolder

/** Persistensi lokal pengaturan tampilan; tidak memuat data akun atau kredensial. */
class DisplaySettingsStore(context: Context) {
    private val preferences = context.applicationContext.getSharedPreferences(
        FILE_NAME,
        Context.MODE_PRIVATE,
    )

    fun load(): DisplaySettingsHolder {
        val style = preferences.getString(KEY_STYLE, null)
            ?.let { saved -> ThemeStyle.entries.firstOrNull { it.name == saved } }
            ?: ThemeStyle.System
        return DisplaySettingsHolder(
            style = style,
            dynamicColor = preferences.getBoolean(KEY_DYNAMIC_COLOR, false),
            reduceMotion = preferences.getBoolean(KEY_REDUCE_MOTION, false),
        )
    }

    fun save(settings: DisplaySettingsHolder) {
        preferences.edit()
            .putString(KEY_STYLE, settings.style.name)
            .putBoolean(KEY_DYNAMIC_COLOR, settings.dynamicColor)
            .putBoolean(KEY_REDUCE_MOTION, settings.reduceMotion)
            .apply()
    }

    private companion object {
        const val FILE_NAME = "display-settings"
        const val KEY_STYLE = "theme-style"
        const val KEY_DYNAMIC_COLOR = "dynamic-color"
        const val KEY_REDUCE_MOTION = "reduce-motion"
    }
}
