package market.femi

import androidx.compose.runtime.remember
import androidx.compose.ui.uikit.OnFocusBehavior
import androidx.compose.ui.window.ComposeUIViewController
import market.femi.ui.State
import market.femi.ui.UiApp
import platform.UIKit.UIViewController

// The page stays where it is when the keyboard opens: a page makes room for the keyboard itself with ime_padding.
fun MainViewController(): UIViewController = ComposeUIViewController(configure = { onFocusBehavior = OnFocusBehavior.DoNothing }) { UiApp(remember { State("https://femi.market") }) }
