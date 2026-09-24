package market.femi.services

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import io.ktor.client.plugins.auth.authProviders
import io.ktor.client.plugins.auth.providers.BearerAuthProvider
import io.ktor.client.request.get
import io.ktor.client.request.post
import io.ktor.client.request.setBody
import io.ktor.client.statement.readRawBytes
import io.ktor.http.ContentType
import io.ktor.http.contentType
import io.ktor.http.isSuccess
import kotlinx.datetime.LocalDate
import market.femi.models.USER_LIST_USER_RECORD_STRIDE
import market.femi.models.UserListUserRef
import market.femi.models.UserCreateCompanyRef
import market.femi.models.UserCreateServiceUserRef
import market.femi.models.UserUpdateAddressRef
import market.femi.models.UserUpdateDateOfBirthRef
import market.femi.models.writeLongLe

interface UserService {
    var user: UserListUserRef
    suspend fun checkLogin()
    suspend fun login(password: String)
    suspend fun signOut()
    suspend fun createCompany(firstName: String, reason: String): UserListUserRef
    suspend fun createServiceUser(firstName: String, lastName: String): UserListUserRef
    suspend fun getMe(): UserListUserRef
    suspend fun getUser(id: Long): UserListUserRef
    suspend fun listCandidates(): UserListUserRef
    suspend fun listCompanies(): UserListUserRef
    suspend fun listServiceUsers(): UserListUserRef
    suspend fun listStaffs(): UserListUserRef
    suspend fun listCandidate(): UserListUserRef
    suspend fun listCompany(): UserListUserRef
    suspend fun listServiceUser(): UserListUserRef
    suspend fun listStaff(): UserListUserRef
    suspend fun listUser(): UserListUserRef
    suspend fun loginAnonymously()
    suspend fun updateDateOfBirth(id: Long, dateOfBirth: LocalDate, reason: String): UserListUserRef
    suspend fun updateAddress(
        id: Long,
        addressLine1: String?,
        addressLine2: String?,
        town: String?,
        postcode: String?,
        country: String?,
        reason: String,
    ): UserListUserRef
}

fun createRealUserService(kv: KvService, http: HttpService): UserService = RealUserService(kv, http)

class RealUserService(
    private val kv: KvService,
    private val http: HttpService,
    private val log: LogService = createRealLogService("RealUserService"),
    private val url: String = "${kv.apiUrl}/api/user",
) : UserService {

    override var user by mutableStateOf(UserListUserRef(ByteArray(0)))

    override suspend fun checkLogin() {
        if (kv.password.isEmpty()) {
            user = UserListUserRef(ByteArray(0))
            return
        }
        val response = http.client.get("$url/get-me")
        if (!response.status.isSuccess()) {
            user = UserListUserRef(ByteArray(0))
            log.e { "[checkLogin] ${response.status}" }
            return
        }
        user = UserListUserRef(response.readRawBytes())
    }

    override suspend fun login(password: String) {
        kv.password = password
        http.client.authProviders.filterIsInstance<BearerAuthProvider>().forEach { it.clearToken() }
        checkLogin()
        if (user.size == 0) error("no user with this password")
    }

    override suspend fun signOut() {
        kv.username = ""
        kv.password = ""
        http.client.authProviders.filterIsInstance<BearerAuthProvider>().forEach { it.clearToken() }
        user = UserListUserRef(ByteArray(0))
    }

    override suspend fun createCompany(firstName: String, reason: String): UserListUserRef {
        val response = http.client.post("$url/create-company") {
            contentType(ContentType.Application.OctetStream)
            setBody(UserCreateCompanyRef().apply { populate(firstName, reason) }.bytes)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createCompany] ${response.status}" }
            error("[createCompany] ${response.status}")
        }
        return UserListUserRef(response.readRawBytes())
    }

    override suspend fun createServiceUser(firstName: String, lastName: String): UserListUserRef {
        val response = http.client.post("$url/create-service-user") {
            contentType(ContentType.Application.OctetStream)
            setBody(UserCreateServiceUserRef().apply { populate(firstName, lastName) }.bytes)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createServiceUser] ${response.status}" }
            error("[createServiceUser] ${response.status}")
        }
        return UserListUserRef(response.readRawBytes())
    }

    override suspend fun getMe(): UserListUserRef {
        val response = http.client.get("$url/get-me")
        if (!response.status.isSuccess()) {
            log.e { "[getMe] ${response.status}" }
            error("[getMe] ${response.status}")
        }
        return UserListUserRef(response.readRawBytes())
    }

    override suspend fun getUser(id: Long): UserListUserRef {
        val response = http.client.post("$url/get-user") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(8).apply { writeLongLe(0, id) })
        }
        if (!response.status.isSuccess()) {
            log.e { "[getUser] ${response.status}" }
            error("[getUser] ${response.status}")
        }
        return UserListUserRef(response.readRawBytes())
    }

    override suspend fun listCandidates(): UserListUserRef {
        val response = http.client.get("$url/list-candidates")
        if (!response.status.isSuccess()) {
            log.e { "[listCandidates] ${response.status}" }
            error("[listCandidates] ${response.status}")
        }
        return UserListUserRef(response.readRawBytes())
    }

    override suspend fun listCompanies(): UserListUserRef {
        val response = http.client.get("$url/list-companies")
        if (!response.status.isSuccess()) {
            log.e { "[listCompanies] ${response.status}" }
            error("[listCompanies] ${response.status}")
        }
        return UserListUserRef(response.readRawBytes())
    }

    override suspend fun listServiceUsers(): UserListUserRef {
        val response = http.client.get("$url/list-service-users")
        if (!response.status.isSuccess()) {
            log.e { "[listServiceUsers] ${response.status}" }
            error("[listServiceUsers] ${response.status}")
        }
        return UserListUserRef(response.readRawBytes())
    }

    override suspend fun listStaffs(): UserListUserRef {
        val response = http.client.get("$url/list-staffs")
        if (!response.status.isSuccess()) {
            log.e { "[listStaffs] ${response.status}" }
            error("[listStaffs] ${response.status}")
        }
        return UserListUserRef(response.readRawBytes())
    }

    override suspend fun listCandidate(): UserListUserRef {
        val response = http.client.get("$url/list-candidate")
        if (!response.status.isSuccess()) {
            log.e { "[listCandidate] ${response.status}" }
            error("[listCandidate] ${response.status}")
        }
        return UserListUserRef(response.readRawBytes())
    }

    override suspend fun listCompany(): UserListUserRef {
        val response = http.client.get("$url/list-company")
        if (!response.status.isSuccess()) {
            log.e { "[listCompany] ${response.status}" }
            error("[listCompany] ${response.status}")
        }
        return UserListUserRef(response.readRawBytes())
    }

    override suspend fun listServiceUser(): UserListUserRef {
        val response = http.client.get("$url/list-service-user")
        if (!response.status.isSuccess()) {
            log.e { "[listServiceUser] ${response.status}" }
            error("[listServiceUser] ${response.status}")
        }
        return UserListUserRef(response.readRawBytes())
    }

    override suspend fun listStaff(): UserListUserRef {
        val response = http.client.get("$url/list-staff")
        if (!response.status.isSuccess()) {
            log.e { "[listStaff] ${response.status}" }
            error("[listStaff] ${response.status}")
        }
        return UserListUserRef(response.readRawBytes())
    }

    override suspend fun listUser(): UserListUserRef {
        val response = http.client.get("$url/list-user")
        if (!response.status.isSuccess()) {
            log.e { "[listUser] ${response.status}" }
            error("[listUser] ${response.status}")
        }
        return UserListUserRef(response.readRawBytes())
    }

    override suspend fun loginAnonymously() {
        val response = http.client.post("$url/login-anonymously")
        if (!response.status.isSuccess()) {
            log.e { "[loginAnonymously] ${response.status}" }
            error("[loginAnonymously] ${response.status}")
        }
        val userRef = UserListUserRef(response.readRawBytes())
        kv.username = userRef.username() ?: error("login anonymously returned no username")
        login(userRef.password() ?: error("login anonymously returned no password"))
    }

    override suspend fun updateDateOfBirth(id: Long, dateOfBirth: LocalDate, reason: String): UserListUserRef {
        val response = http.client.post("$url/update-date-of-birth") {
            contentType(ContentType.Application.OctetStream)
            setBody(UserUpdateDateOfBirthRef().apply { populate(id.toULong(), dateOfBirth.toEpochDays().toInt(), reason) }.bytes)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateDateOfBirth] ${response.status}" }
            error("[updateDateOfBirth] ${response.status}")
        }
        return UserListUserRef(response.readRawBytes())
    }

    override suspend fun updateAddress(
        id: Long,
        addressLine1: String?,
        addressLine2: String?,
        town: String?,
        postcode: String?,
        country: String?,
        reason: String,
    ): UserListUserRef {
        val response = http.client.post("$url/update-address") {
            contentType(ContentType.Application.OctetStream)
            setBody(
                UserUpdateAddressRef().apply {
                    populate(id.toULong(), addressLine1, addressLine2, town, postcode, country, reason)
                }.bytes,
            )
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateAddress] ${response.status}" }
            error("[updateAddress] ${response.status}")
        }
        return UserListUserRef(response.readRawBytes())
    }
}
