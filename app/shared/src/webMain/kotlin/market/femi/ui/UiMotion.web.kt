package market.femi.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Offset
import org.w3c.dom.events.Event


@Composable
actual fun reduceMotion(): Boolean =
    remember { kotlinx.browser.window.matchMedia("(prefers-reduced-motion: reduce)").matches }
