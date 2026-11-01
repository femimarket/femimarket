package market.femi

import androidx.compose.runtime.remember
import androidx.compose.ui.window.ComposeUIViewController
import market.femi.ui.State
import market.femi.ui.UiApp
import platform.UIKit.UIViewController

fun MainViewController(): UIViewController = ComposeUIViewController { UiApp(remember { State("https://femi.market") }) }
