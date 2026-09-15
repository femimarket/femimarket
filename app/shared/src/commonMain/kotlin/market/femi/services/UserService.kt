package market.femi.services

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import io.ktor.client.plugins.auth.authProviders
import io.ktor.client.plugins.auth.providers.BearerAuthProvider
import market.femi.user.apis.UsersApi

interface UserService {
    val userId: String
    suspend fun checkLogin()
    suspend fun login(password: String)
    suspend fun loginAnonymously()
    suspend fun signOut()
}

fun createRealUserService(kv: KvService, http: HttpService): UserService = RealOpenApiUserService(kv, http)

class RealOpenApiUserService(
    private val kv: KvService,
    private val http: HttpService,
    private val log: LogService = createRealLogService("RealOpenApiUserService"),
    private val url: String = "${kv.apiUrl}/api/user",
) : UserService {

    override var userId by mutableStateOf("")
        private set

    override suspend fun checkLogin() {
        if (kv.password.isEmpty()) {
            userId = ""
            return
        }
        val response = UsersApi(url, http.client).me()
        if (!response.success) {
            userId = ""
            log.e { "[checkLogin] ${response.status}" }
            return
        }
        userId = response.body().id
    }

    override suspend fun login(password: String) {
        kv.password = password
        http.client.authProviders.filterIsInstance<BearerAuthProvider>().forEach { it.clearToken() }
        checkLogin()
        if (userId.isEmpty()) error("no user with this password")
    }

    override suspend fun loginAnonymously() {
        val response = UsersApi(url, http.client).loginAnonymously()
        if (!response.success) {
            log.e { "[loginAnonymously] ${response.status}" }
            error("[loginAnonymously] ${response.status}")
        }
        val user = response.body()
        kv.username = user.username ?: error("login anonymously returned no username")
        login(user.password ?: error("login anonymously returned no password"))
    }

    override suspend fun signOut() {
        kv.username = ""
        kv.password = ""
        http.client.authProviders.filterIsInstance<BearerAuthProvider>().forEach { it.clearToken() }
        userId = ""
    }
}
