package market.femi.ui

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
    val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    val nav = RouterState(this)
    val uiSeeds = mutableStateMapOf<String, Color>()
}
