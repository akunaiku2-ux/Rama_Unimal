package app.ramaunimal.core.designsystem.theme

import androidx.compose.material3.Typography
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight

/** Skala tipografi Material 3 bawaan. */
internal val RamaTypography: Typography = Typography()

/**
 * Angka tabular (`fontFeatureSettings = "tnum"`) agar digit selebar satu sama lain.
 * Wajib untuk jumlah koleksi, tahun, ukuran berkas, nomor halaman, dan progres unduhan.
 */
fun TextStyle.tabularNumbers(): TextStyle = copy(fontFeatureSettings = "tnum")

/** Gaya angka penekanan untuk statistik (tebal + angka tabular). */
fun TextStyle.emphasizedNumbers(): TextStyle =
    copy(fontWeight = FontWeight.SemiBold, fontFeatureSettings = "tnum")
