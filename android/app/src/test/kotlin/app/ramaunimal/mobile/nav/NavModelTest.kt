package app.ramaunimal.mobile.nav

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** Uji model navigasi murni F2 — tanpa Android, berjalan sebagai unit JVM. */
class NavModelTest {

    @Test
    fun initialStackIsHome() {
        val stack = NavModel.initial()
        assertEquals(listOf(ScreenKey.HOME), stack)
        assertEquals(Tab.Home, NavModel.tabOf(stack))
    }

    @Test
    fun encodeDecodeRoundTrip() {
        val stack = listOf(ScreenKey.BROWSE, ScreenKey.SEARCH, ScreenKey.detail("101"))
        assertEquals(stack, NavModel.decode(NavModel.encode(stack)))
    }

    @Test
    fun decodeEmptyFallsBackToHome() {
        assertEquals(NavModel.initial(), NavModel.decode(""))
        assertEquals(NavModel.initial(), NavModel.decode(",,,"))
    }

    @Test
    fun selectTabResetsStackToRoot() {
        val stack = listOf(ScreenKey.HOME, ScreenKey.detail("101"))
        val next = NavModel.selectTab(stack, Tab.Library)
        assertEquals(listOf(ScreenKey.LIBRARY), next)
        assertEquals(Tab.Library, NavModel.tabOf(next))
    }

    @Test
    fun selectActiveTabResetsStackToRoot() {
        // Menekan tab yang sedang aktif mengembalikan ke akar tab (bukan
        // mempertahankan layar terdorong di atasnya).
        val stack = listOf(ScreenKey.HOME, ScreenKey.SEARCH)
        assertEquals(listOf(ScreenKey.HOME), NavModel.selectTab(stack, Tab.Home))
    }

    @Test
    fun pushAppendsAndIgnoresDuplicateTop() {
        var stack = NavModel.initial()
        stack = NavModel.push(stack, ScreenKey.detail("101"))
        assertEquals(listOf(ScreenKey.HOME, ScreenKey.detail("101")), stack)
        val same = NavModel.push(stack, ScreenKey.detail("101"))
        assertEquals(stack, same)
    }

    @Test
    fun popNeverRemovesRoot() {
        var stack = NavModel.initial()
        assertFalse(NavModel.canPop(stack))
        assertEquals(stack, NavModel.pop(stack))

        stack = NavModel.push(stack, ScreenKey.SETTINGS)
        assertTrue(NavModel.canPop(stack))
        stack = NavModel.pop(stack)
        assertEquals(NavModel.initial(), stack)
        assertEquals(stack, NavModel.pop(stack))
    }

    @Test
    fun detailKeyRoundTripsId() {
        val key = ScreenKey.detail("101")
        assertEquals("detail:101", key)
        assertTrue(key.startsWith(ScreenKey.DETAIL_PREFIX))
        assertEquals("101", key.removePrefix(ScreenKey.DETAIL_PREFIX))
    }
}
