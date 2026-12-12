package app.ramaunimal.mobile.reader

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** Uji unit JVM murni untuk mesin state pembaca PDF. */
class ReaderModelTest {

    @Test
    fun opened_dengan_halaman_masuk_ready_di_awal() {
        val model = ReaderModel()
        model.opened(12)
        assertEquals(ReaderState.Ready(pageCount = 12, pageIndex = 0), model.state)
    }

    @Test
    fun opened_tanpa_halaman_gagal_empty() {
        val model = ReaderModel()
        model.opened(0)
        assertEquals(ReaderState.Failed("empty"), model.state)
        model.opened(-3)
        assertEquals(ReaderState.Failed("empty"), model.state)
    }

    @Test
    fun navigasi_halaman_menghormati_batas() {
        val model = ReaderModel()
        model.opened(3)

        model.previousPage()
        assertEquals(0, (model.state as ReaderState.Ready).pageIndex)

        model.nextPage()
        model.nextPage()
        model.nextPage() // melewati batas — diabaikan
        assertEquals(2, (model.state as ReaderState.Ready).pageIndex)

        model.jumpTo(99)
        assertEquals(2, (model.state as ReaderState.Ready).pageIndex)
        model.jumpTo(-5)
        assertEquals(0, (model.state as ReaderState.Ready).pageIndex)
    }

    @Test
    fun jumpTo_tanpa_ready_diam() {
        val model = ReaderModel()
        model.jumpTo(3)
        assertTrue(model.state is ReaderState.Idle)
    }

    @Test
    fun onChange_dipanggil_pada_setiap_transisi() {
        val model = ReaderModel()
        val riwayat = mutableListOf<ReaderState>()
        model.onChange = { riwayat += it }

        model.loading()
        model.opened(2)
        model.nextPage()
        model.fail("render")
        model.reset()

        assertEquals(
            listOf(
                ReaderState.Loading,
                ReaderState.Ready(2, 0),
                ReaderState.Ready(2, 1),
                ReaderState.Failed("render"),
                ReaderState.Idle,
            ),
            riwayat,
        )
    }
}
