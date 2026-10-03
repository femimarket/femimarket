package market.femi.services

import io.ktor.client.HttpClient
import io.ktor.client.plugins.auth.Auth
import io.ktor.client.plugins.auth.providers.BearerTokens
import io.ktor.client.plugins.auth.providers.bearer
import io.ktor.client.plugins.contentnegotiation.ContentNegotiation
import io.ktor.serialization.kotlinx.json.json
import market.femi.AppJson
import market.femi.NAMESPACE_MUSIC
import market.femi.NAMESPACE_TIMESHEET

interface HttpService {
    val client: HttpClient
}

fun createRealHttpService(kv: KvService): HttpService = RealHttpService(kv)

class RealHttpService(
    private val kv: KvService,
) : HttpService {
    override val client: HttpClient = HttpClient {
        install(ContentNegotiation) {
            json(AppJson)
        }
        install(Auth) {
            bearer {
                loadTokens {
                    BearerTokens(kv.password, null)
                }
                sendWithoutRequest { request -> NAMESPACE_MUSIC !in request.url.pathSegments && NAMESPACE_TIMESHEET !in request.url.pathSegments }
            }
            bearer {
                loadTokens {
                    BearerTokens(kv.musicPassword, null)
                }
                sendWithoutRequest { request -> NAMESPACE_MUSIC in request.url.pathSegments }
            }
            bearer {
                loadTokens {
                    BearerTokens(kv.timesheetPassword, null)
                }
                sendWithoutRequest { request -> NAMESPACE_TIMESHEET in request.url.pathSegments }
            }
        }
    }
}
