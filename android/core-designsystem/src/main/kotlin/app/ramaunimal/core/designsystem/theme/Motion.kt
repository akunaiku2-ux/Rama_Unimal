package app.ramaunimal.core.designsystem.theme

import androidx.compose.animation.core.AnimationSpec
import androidx.compose.animation.core.snap
import androidx.compose.material3.MotionScheme

/**
 * Skema gerak tanpa animasi untuk opsi "Matikan animasi".
 *
 * Setiap transisi diselesaikan seketika ([snap]) sehingga isi tetak berubah posisi
 * secara halus, tetapi tanpa gerak. Dipakai menggantikan `MotionScheme.expressive()`.
 */
private object ReducedMotionScheme : MotionScheme {
    override fun <T> defaultSpatialSpec(): AnimationSpec<T> = snap()
    override fun <T> fastSpatialSpec(): AnimationSpec<T> = snap()
    override fun <T> slowSpatialSpec(): AnimationSpec<T> = snap()
    override fun <T> defaultEffectsSpec(): AnimationSpec<T> = snap()
    override fun <T> fastEffectsSpec(): AnimationSpec<T> = snap()
    override fun <T> slowEffectsSpec(): AnimationSpec<T> = snap()
}
