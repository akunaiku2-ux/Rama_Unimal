package app.ramaunimal.mobile.ui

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
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.res.stringResource
import app.ramaunimal.core.designsystem.icon.Sym
import app.ramaunimal.mobile.R

/** Tujuan tingkat atas: empat tab pada NavigationBar. */
enum class TopLevelDestination(
    val labelRes: Int,
    val icon: ImageVector,
    val selectedIcon: ImageVector,
) {
    Home(R.string.tab_home, Sym.Home, Sym.HomeFilled),
    Browse(R.string.tab_browse, Sym.Search, Sym.SearchFilled),
    Library(R.string.tab_library, Sym.Bookmark, Sym.BookmarkFilled),
    Account(R.string.tab_account, Sym.Person, Sym.PersonFilled),
}

/** Kerangka aplikasi: satu Scaffold dengan NavigationBar empat tab. */
@Composable
fun RamaApp() {
    var selectedTab by rememberSaveable { mutableIntStateOf(0) }
    val destinations = TopLevelDestination.entries

    Scaffold(
        bottomBar = {
            NavigationBar {
                destinations.forEachIndexed { index, destination ->
                    val selected = index == selectedTab
                    NavigationBarItem(
                        selected = selected,
                        onClick = { selectedTab = index },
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
        when (destinations[selectedTab]) {
            TopLevelDestination.Home -> HomeRoute(modifier)
            TopLevelDestination.Browse -> InProgressRoute(stringResource(R.string.tab_browse), modifier)
            TopLevelDestination.Library -> InProgressRoute(stringResource(R.string.tab_library), modifier)
            TopLevelDestination.Account -> InProgressRoute(stringResource(R.string.tab_account), modifier)
        }
    }
}
