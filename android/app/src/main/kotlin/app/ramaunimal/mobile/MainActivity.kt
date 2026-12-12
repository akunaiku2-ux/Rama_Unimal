package app.ramaunimal.mobile

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.core.splashscreen.SplashScreen.Companion.installSplashScreen
import app.ramaunimal.core.designsystem.theme.RamaTheme
import app.ramaunimal.mobile.ui.RamaApp

/** Activity tunggal aplikasi. Seluruh antarmuka dirender Jetpack Compose (tanpa WebView). */
class MainActivity : ComponentActivity() {

    override fun onCreate(savedInstanceState: Bundle?) {
        installSplashScreen()
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            RamaTheme {
                RamaApp()
            }
        }
    }
}
