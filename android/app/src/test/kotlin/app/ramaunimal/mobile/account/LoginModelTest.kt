package app.ramaunimal.mobile.account

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** Uji unit JVM murni untuk mesin state login akun. */
class LoginModelTest {

    @Test
    fun sukses_membawa_daftar_tautan_dashboard() {
        val model = LoginModel()
        val items = listOf(
            DashboardItem("Profile", "https://rama.unimal.ac.id/cgi/users/home?screen=User%3A%3AView"),
            DashboardItem("Logout", "/cgi/logout"),
        )
        model.succeed(items)
        assertEquals(LoginState.Success(items), model.state)
    }

    @Test
    fun gagal_menyimpan_kode_alasan() {
        val model = LoginModel()
        model.fail("auth")
        assertEquals(LoginState.Failed("auth"), model.state)
        model.fail("network")
        assertEquals(LoginState.Failed("network"), model.state)
    }

    @Test
    fun loading_lalu_reset_ke_idle() {
        val model = LoginModel()
        model.loading()
        assertTrue(model.state is LoginState.Loading)
        model.reset()
        assertEquals(LoginState.Idle, model.state)
    }

    @Test
    fun onChange_dipanggil_pada_setiap_transisi() {
        val model = LoginModel()
        val riwayat = mutableListOf<LoginState>()
        model.onChange = { riwayat += it }

        model.loading()
        model.fail("budget")
        model.reset()
        model.succeed(emptyList())

        assertEquals(
            listOf(
                LoginState.Loading,
                LoginState.Failed("budget"),
                LoginState.Idle,
                LoginState.Success(emptyList()),
            ),
            riwayat,
        )
    }
}
