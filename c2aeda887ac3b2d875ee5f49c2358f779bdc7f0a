package app.ramaunimal.mobile.account

/**
 * Satu tautan navigasi dashboard (label + href) — struktur baca-saja,
 * tanpa nilai data pribadi.
 */
data class DashboardItem(
    val label: String,
    val href: String,
)

/**
 * State mesin login akun — murni Kotlin (tanpa Android), diuji unit JVM.
 *
 * `Failed.reason` kode mesin agar lapisan UI memetakan ke teks terjemahan:
 * `"auth"` (kredensial ditolak), `"network"` (jaringan/server bermasalah),
 * `"budget"` (anggaran permintaan habis), `"internal"` (keadaan tak
 * terduga). `Success.items` hanya struktur navigasi dashboard.
 */
sealed interface LoginState {
    data object Idle : LoginState

    data object Loading : LoginState

    data class Success(
        val items: List<DashboardItem>,
    ) : LoginState

    data class Failed(
        val reason: String,
    ) : LoginState
}

class LoginModel {
    var state: LoginState = LoginState.Idle
        private set

    /** Dipanggil tiap state berubah — dipasang oleh layer Compose. */
    var onChange: ((LoginState) -> Unit)? = null

    private fun set(next: LoginState) {
        state = next
        onChange?.invoke(next)
    }

    fun loading() = set(LoginState.Loading)

    fun succeed(items: List<DashboardItem>) = set(LoginState.Success(items))

    fun fail(reason: String) = set(LoginState.Failed(reason))

    fun reset() = set(LoginState.Idle)
}
