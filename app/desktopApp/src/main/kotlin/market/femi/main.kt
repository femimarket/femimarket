package market.femi

import androidx.compose.runtime.remember
import androidx.compose.ui.window.Window
import androidx.compose.ui.window.application
import market.femi.ui.State
import market.femi.ui.UiApp

fun main() = application {
    Window(
        onCloseRequest = ::exitApplication,
        title = "Femi",
    ) {
        UiApp(remember { State("https://femi.market") })
    }
}
