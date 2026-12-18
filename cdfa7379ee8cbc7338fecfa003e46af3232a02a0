package app.ramaunimal.mobile.reader

/**
 * State mesin pembaca PDF — murni Kotlin (tanpa Android), diuji unit JVM.
 *
 * `Failed.reason` kode mesin agar lapisan UI memetakan ke teks terjemahan:
 * `"empty"` (berkas tanpa halaman), `"render"` (halaman gagal dirender),
 * `"download"` (pengunduhan gagal).
 */
sealed interface ReaderState {
    data object Idle : ReaderState

    data object Loading : ReaderState

    data class Ready(
        val pageCount: Int,
        val pageIndex: Int,
    ) : ReaderState

    data class Failed(
        val reason: String,
    ) : ReaderState
}

class ReaderModel {
    var state: ReaderState = ReaderState.Idle
        private set

    /** Dipanggil tiap state berubah — dipasang oleh layer Compose. */
    var onChange: ((ReaderState) -> Unit)? = null

    private fun set(next: ReaderState) {
        state = next
        onChange?.invoke(next)
    }

    fun loading() = set(ReaderState.Loading)

    fun fail(reason: String) = set(ReaderState.Failed(reason))

    /** Sumber terbuka: `pageCount` halaman; 0 atau kurang = gagal. */
    fun opened(pageCount: Int) {
        if (pageCount <= 0) {
            set(ReaderState.Failed("empty"))
        } else {
            set(ReaderState.Ready(pageCount, 0))
        }
    }

    fun nextPage() {
        val s = state
        if (s is ReaderState.Ready && s.pageIndex + 1 < s.pageCount) {
            set(s.copy(pageIndex = s.pageIndex + 1))
        }
    }

    fun previousPage() {
        val s = state
        if (s is ReaderState.Ready && s.pageIndex > 0) {
            set(s.copy(pageIndex = s.pageIndex - 1))
        }
    }

    fun jumpTo(index: Int) {
        val s = state
        if (s is ReaderState.Ready) {
            set(s.copy(pageIndex = index.coerceIn(0, s.pageCount - 1)))
        }
    }

    fun reset() = set(ReaderState.Idle)
}
