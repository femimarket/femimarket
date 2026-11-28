package market.femi

import androidx.compose.runtime.remember
import androidx.compose.ui.window.Window
import androidx.compose.ui.window.application
import io.github.vinceglb.filekit.FileKit
import market.femi.ui.State
import market.femi.ui.UiApp

fun main() {
    FileKit.init(appId = "market.femi")
    application {
        Window(
            onCloseRequest = ::exitApplication,
            title = "Femi",
        ) {
            UiApp(remember { State("https://femi.market") })
        }
    }
}
