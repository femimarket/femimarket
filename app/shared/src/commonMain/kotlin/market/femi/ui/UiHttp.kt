package market.femi.ui

import com.russhwolf.settings.Settings
import io.ktor.client.HttpClient
import io.ktor.client.plugins.HttpTimeout

/** HTTP for the screens: a request carries no login of its own. A screen that needs one sends it itself with `basic`. */
class Http(private val kv: Settings) {
    val client: HttpClient = HttpClient {
        install(HttpTimeout) {
            requestTimeoutMillis = 600_000
            socketTimeoutMillis = 600_000
        }
    }
}
