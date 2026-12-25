package app.ramaunimal.mobile.ui

import androidx.compose.ui.unit.dp
import androidx.compose.foundation.layout.WindowInsets
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Icon
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.res.stringResource
import app.ramaunimal.core.designsystem.icon.Sym
import app.ramaunimal.mobile.R
import app.ramaunimal.mobile.account.LoginModel
import app.ramaunimal.mobile.nav.NavModel
import app.ramaunimal.mobile.nav.ScreenKey
import app.ramaunimal.mobile.nav.Tab
import app.ramaunimal.mobile.ui.account.AccountRoute
import app.ramaunimal.mobile.ui.browse.BrowseRoute
import app.ramaunimal.mobile.ui.detail.DetailRoute
import app.ramaunimal.mobile.ui.home.HomeRoute
import app.ramaunimal.mobile.ui.library.LibraryRoute
import app.ramaunimal.mobile.ui.reader.EpubReaderRoute
import app.ramaunimal.mobile.ui.reader.ReaderRoute
import app.ramaunimal.mobile.ui.search.SearchRoute
import app.ramaunimal.mobile.ui.settings.DisplaySettings
import app.ramaunimal.mobile.ui.settings.SettingsRoute

/** Tujuan tingkat atas: empat tab pada NavigationBar. */
enum class TopLevelDestination(
    val tab: Tab,
    val labelRes: Int,
    val icon: ImageVector,
    val selectedIcon: ImageVector,
) {
    Home(Tab.Home, R.string.tab_home, Sym.Home, Sym.HomeFilled),
    Browse(Tab.Browse, R.string.tab_browse, Sym.Search, Sym.SearchFilled),
    Library(Tab.Library, R.string.tab_library, Sym.Bookmark, Sym.BookmarkFilled),
    Account(Tab.Account, R.string.tab_account, Sym.Person, Sym.PersonFilled),
}

/**
 * Kerangka aplikasi F2: Scaffold dengan NavigationBar empat tab dan tumpukan
 * layar tunggal (detail, pencarian, pengaturan didorong ke atas tab aktif).
 */
@Composable
fun RamaApp(
    settings: DisplaySettingsHolder,
    onSettingsChange: (DisplaySettingsHolder) -> Unit,
) {
    var stackText by rememberSaveable { mutableStateOf(NavModel.encode(NavModel.initial())) }
    val loginModel = remember { LoginModel() }
    val stack = NavModel.decode(stackText)
    val activeTab = NavModel.tabOf(stack)

    fun commit(next: List<String>) {
        stackText = NavModel.encode(next)
    }

    // Tombol kembali menguras tumpukan; layar dengan state internal menangani
    // lebih dulu (LIFO — handler terakhir yang aktif).
    BackHandler(enabled = NavModel.canPop(stack)) {
        commit(NavModel.pop(stack))
    }

    Scaffold(
        contentWindowInsets = WindowInsets(0.dp, 0.dp, 0.dp, 0.dp),
        bottomBar = {
            NavigationBar {
                TopLevelDestination.entries.forEach { destination ->
                    val selected = destination.tab == activeTab
                    NavigationBarItem(
                        selected = selected,
                        onClick = { commit(NavModel.selectTab(stack, destination.tab)) },
                        icon = {
                            Icon(
                                imageVector = if (selected) destination.selectedIcon else destination.icon,
                                contentDescription = null,
                            )
                        },
                        label = { Text(stringResource(destination.labelRes)) },
                    )
                }
            }
        },
    ) { innerPadding ->
        val modifier = Modifier
            .fillMaxSize()
            .padding(innerPadding)
            .consumeWindowInsets(innerPadding)
        when (val key = stack.last()) {
            ScreenKey.HOME -> HomeRoute(
                onOpenSearch = { commit(NavModel.push(stack, ScreenKey.SEARCH)) },
                onOpenSettings = { commit(NavModel.push(stack, ScreenKey.SETTINGS)) },
                onOpenDetail = { id -> commit(NavModel.push(stack, ScreenKey.detail(id))) },
                modifier = modifier,
            )

            ScreenKey.BROWSE -> BrowseRoute(
                onOpenDetail = { id -> commit(NavModel.push(stack, ScreenKey.detail(id))) },
                modifier = modifier,
            )

            ScreenKey.LIBRARY -> LibraryRoute(
                onOpenReader = { path ->
                    commit(NavModel.push(stack, ScreenKey.reader(path)))
                },
                modifier = modifier,
            )

            ScreenKey.ACCOUNT -> AccountRoute(
                model = loginModel,
                onOpenSettings = { commit(NavModel.push(stack, ScreenKey.SETTINGS)) },
                modifier = modifier,
            )

            ScreenKey.SEARCH -> SearchRoute(
                onBack = { commit(NavModel.pop(stack)) },
                onOpenDetail = { id -> commit(NavModel.push(stack, ScreenKey.detail(id))) },
                modifier = modifier,
            )

            ScreenKey.SETTINGS -> SettingsRoute(
                settings = DisplaySettings(
                    style = settings.style,
                    dynamicColor = settings.dynamicColor,
                    reduceMotion = settings.reduceMotion,
                ),
                onChange = { next ->
                    onSettingsChange(
                        DisplaySettingsHolder(
                            style = next.style,
                            dynamicColor = next.dynamicColor,
                            reduceMotion = next.reduceMotion,
                        ),
                    )
                },
                onBack = { commit(NavModel.pop(stack)) },
                modifier = modifier,
            )

            ScreenKey.READER -> ReaderRoute(
                onBack = { commit(NavModel.pop(stack)) },
                modifier = modifier,
            )

            else -> {
                if (key.startsWith(ScreenKey.READER_PREFIX)) {
                    val path = key.removePrefix(ScreenKey.READER_PREFIX)
                    if (path.endsWith(".epub", ignoreCase = true)) {
                        EpubReaderRoute(
                            filePath = path,
                            onBack = { commit(NavModel.pop(stack)) },
                            modifier = modifier,
                        )
                    } else {
                        ReaderRoute(
                            filePath = path,
                            onBack = { commit(NavModel.pop(stack)) },
                            modifier = modifier,
                        )
                    }
                } else if (key.startsWith(ScreenKey.DETAIL_PREFIX)) {
                    DetailRoute(
                        itemId = key.removePrefix(ScreenKey.DETAIL_PREFIX),
                        onBack = { commit(NavModel.pop(stack)) },
                        onOpenReader = { path ->
                            commit(NavModel.push(stack, ScreenKey.reader(path)))
                        },
                        modifier = modifier,
                    )
                } else {
                    // Kunci tak dikenal (decode rusak) — pulihkan ke Beranda.
                    HomeRoute(
                        onOpenSearch = { commit(NavModel.push(stack, ScreenKey.SEARCH)) },
                        onOpenSettings = { commit(NavModel.push(stack, ScreenKey.SETTINGS)) },
                        onOpenDetail = { id -> commit(NavModel.push(stack, ScreenKey.detail(id))) },
                        modifier = modifier,
                    )
                }
            }
        }
    }
}
