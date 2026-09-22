package market.femi.services

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import io.ktor.client.plugins.auth.authProviders
import io.ktor.client.plugins.auth.providers.BearerAuthProvider
import market.femi.user.apis.UsersApi
import market.femi.user.models.User

interface UserService {
    var user: User?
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

    override var user by mutableStateOf<User?>(null)

    override suspend fun checkLogin() {
        if (kv.password.isEmpty()) {
            user = null
            return
        }
        val response = UsersApi(url, http.client).getMe()
        if (!response.success) {
            user = null
            log.e { "[checkLogin] ${response.status}" }
            return
        }
        user = response.body()
    }

    override suspend fun login(password: String) {
        kv.password = password
        http.client.authProviders.filterIsInstance<BearerAuthProvider>().forEach { it.clearToken() }
        checkLogin()
        if (user == null) error("no user with this password")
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
        user = null
    }
}
