package market.femi.ui

import androidx.compose.runtime.setValue
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.ui.graphics.Color
import co.touchlab.kermit.Logger
import com.russhwolf.settings.Settings
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob

/** What the reader has, as a browser has it: the site's address, the site's storage, HTTP with the Basic login,
 *  audio, the history and each page's colour. */
class State(val apiUrl: String, val kv: Settings = Settings()) {
    val logger = Logger
    val http = Http(kv)
    val audio = Audio()
    // The timeline engine, made on first use: making it opens the sound device.
    val mediaLazy = lazy { Media() }
    val media by mediaLazy
    val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    val nav = RouterState(this)
    val tables = Tables()
    // The background jobs `launch` steps started, one per name for the whole app.
    val jobs = HashMap<String, kotlinx.coroutines.Job>()
    // The window's size class as Material's adaptive library reports it, kept by the Router for is_width_at_least_breakpoint.
    var windowSizeClass by androidx.compose.runtime.mutableStateOf<androidx.window.core.layout.WindowSizeClass?>(null)
    val uiSeeds = mutableStateMapOf<String, Color>()
    // Each screen's palette style, by name, when its seed came with one.
    val uiStyles = mutableStateMapOf<String, com.materialkolor.PaletteStyle>()
}
