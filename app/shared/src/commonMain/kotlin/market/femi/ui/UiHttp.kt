package market.femi.ui

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import com.russhwolf.settings.Settings
import io.ktor.client.HttpClient
import io.ktor.client.plugins.HttpSend
import io.ktor.client.plugins.HttpTimeout
import io.ktor.client.plugins.plugin
import io.ktor.client.request.HttpRequestPipeline
import io.ktor.http.HttpHeaders
import io.ktor.http.HttpStatusCode
import kotlin.io.encoding.Base64
import kotlinx.coroutines.CompletableDeferred

/** One question the login dialog shows: the site and realm asking, whether the last login was refused, and where the answer goes. */
class BasicAsk(val site: String, val realm: String, val wrong: Boolean, val answer: CompletableDeferred<String?>)

/** The login dialog's question, like a browser's: a 401 with WWW-Authenticate: Basic sets `asking` and waits for "username:password", or null on Cancel. */
class BasicLogin {
    var asking by mutableStateOf<BasicAsk?>(null)

    suspend fun ask(site: String, realm: String, wrong: Boolean): String? {
        val answer = CompletableDeferred<String?>()
        asking = BasicAsk(site, realm, wrong, answer)
        try {
            return answer.await()
        } finally {
            asking = null
        }
    }
}

/** HTTP as a browser does it: a request carries no login of its own, and a 401 with WWW-Authenticate: Basic is asked
 *  in the login dialog, kept, and sent again to that site at or under that path. */
class Http(private val kv: Settings) {
    val client: HttpClient = HttpClient {
        install(HttpTimeout) {
            requestTimeoutMillis = 600_000
            socketTimeoutMillis = 600_000
        }
    }

    val basicLogin = BasicLogin()

    // Every Basic login given, as a browser keeps them: one line per site and realm, "site\trealm\tpath\tusername:password",
    // kept in kv so a restart asks nothing. A request to that site at or under that path sends it unasked.
    private val basicLogins: MutableList<List<String>> =
        (kv.getStringOrNull("http.basic") ?: "").lines().filter { it.isNotEmpty() }.map { it.split("\t") }.toMutableList()

    /** The username of the Basic login saved for this address, or "" when none was given. */
    fun basicUsername(url: String): String {
        val address = io.ktor.http.Url(url)
        val site = "${address.host}:${address.port}"
        val saved = basicLogins.firstOrNull { it[0] == site && address.encodedPath.startsWith(it[2]) } ?: return ""
        return saved[3].substringBefore(':')
    }

    init {
        client.requestPipeline.intercept(HttpRequestPipeline.Before) {
            val site = "${context.url.host}:${context.url.port}"
            val saved = basicLogins.firstOrNull { it[0] == site && context.url.build().encodedPath.startsWith(it[2]) }
            if (saved != null && !context.headers.contains(HttpHeaders.Authorization))
                context.headers[HttpHeaders.Authorization] = "Basic ${Base64.encode(saved[3].encodeToByteArray())}"
        }
        client.plugin(HttpSend).intercept { request ->
            var call = execute(request)
            while (call.response.status == HttpStatusCode.Unauthorized) {
                val challenge = call.response.headers[HttpHeaders.WWWAuthenticate] ?: break
                if (!challenge.startsWith("Basic")) break
                val site = "${request.url.host}:${request.url.port}"
                val realm = challenge.substringAfter("realm=\"", "").substringBefore('"')
                val wrong = request.headers[HttpHeaders.Authorization]?.startsWith("Basic") == true
                val login = basicLogin.ask(site, realm, wrong) ?: break
                val path = request.url.build().encodedPath
                val kept = basicLogins.firstOrNull { it[0] == site && it[1] == realm }
                basicLogins.remove(kept)
                basicLogins.add(listOf(site, realm, if (kept != null && path.startsWith(kept[2])) kept[2] else path, login))
                kv.putString("http.basic", basicLogins.joinToString("\n") { it.joinToString("\t") })
                request.headers[HttpHeaders.Authorization] = "Basic ${Base64.encode(login.encodeToByteArray())}"
                call = execute(request)
            }
            call
        }
    }
}
