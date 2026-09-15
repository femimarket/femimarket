package market.femi.services

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import io.ktor.client.call.body
import io.ktor.client.request.get
import io.ktor.client.request.post
import io.ktor.client.request.setBody
import io.ktor.client.statement.bodyAsText
import io.ktor.http.ContentType
import io.ktor.http.contentType
import io.ktor.http.isSuccess
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import market.femi.care.apis.ShiftsApi
import market.femi.user.apis.UsersApi
import kotlinx.datetime.LocalDate
import market.femi.care.models.Shift
import market.femi.care.models.ShiftPutRule
import market.femi.user.models.User
import market.femi.user.models.UserPutDateOfBirth
import market.femi.user.models.UserPostServiceUser

@Serializable
data class CandidateName(
    val id: Int,
    @SerialName("candidate_id") val candidateId: String,
    @SerialName("first_name") val firstName: String,
    @SerialName("last_name") val lastName: String,
    @SerialName("created_at") val createdAt: String,
)


interface CareService {
    suspend fun createCandidate(): String
    suspend fun createCandidateName(candidateId: String, firstName: String, lastName: String)
    suspend fun getCandidateName(candidateId: String): CandidateName
    suspend fun getShiftsNearby(postcode: String, min: Int, max: Int): String
    suspend fun createServiceUser(firstName: String, lastName: String): User
    suspend fun getUser(id: String): User
    suspend fun updateDateOfBirth(id: String, dateOfBirth: LocalDate): User
    suspend fun listServiceUsers(): List<User>
    suspend fun listServiceUserShifts(id: String): List<Shift>
    suspend fun getShift(id: String): Shift
    suspend fun updateShiftRule(id: String, shiftPutRule: ShiftPutRule): Shift
    suspend fun listStaffs(): List<User>
    suspend fun listCandidates(): List<User>
    suspend fun listCompanies(): List<User>
    var user: User?
    val users: List<User>
    suspend fun getMe()
}

fun createRealCareService(kv: KvService, http: HttpService): CareService = RealOpenApiCareService(kv, http)

class RealOpenApiCareService(
    private val kv: KvService,
    private val http: HttpService,
    private val log: LogService=createRealLogService("RealOpenApiCareService"),
    private val url: String = "${kv.apiUrl}/api/care",
    private val userUrl: String = "${kv.apiUrl}/api/user"
) : CareService {

    override var user by mutableStateOf<User?>(null)
    override var users by mutableStateOf<List<User>>(emptyList())

    override suspend fun updateDateOfBirth(id: String, dateOfBirth: LocalDate): User {
        val response = UsersApi(userUrl, http.client).dateOfBirth(id, UserPutDateOfBirth(dateOfBirth, "!REPLACE_ME!"))
        if (!response.success) {
            log.e { "[updateDateOfBirth] ${response.status}" }
            error("[updateDateOfBirth] ${response.status}")
        }
        return response.body()
    }

    override suspend fun listServiceUsers(): List<User> {
        val response = UsersApi(userUrl, http.client).serviceUsers()
        if (!response.success) {
            log.e { "[listServiceUsers] ${response.status}" }
            error("[listServiceUsers] ${response.status}")
        }
        return response.body()
    }

    override suspend fun listStaffs(): List<User> {
        val response = UsersApi(userUrl, http.client).staffs()
        if (!response.success) {
            log.e { "[listStaffs] ${response.status}" }
            error("[listStaffs] ${response.status}")
        }
        return response.body()
    }

    override suspend fun listCandidates(): List<User> {
        val response = UsersApi(userUrl, http.client).candidates()
        if (!response.success) {
            log.e { "[listCandidates] ${response.status}" }
            error("[listCandidates] ${response.status}")
        }
        return response.body()
    }

    override suspend fun listCompanies(): List<User> {
        val response = UsersApi(userUrl, http.client).companies()
        if (!response.success) {
            log.e { "[listCompanies] ${response.status}" }
            error("[listCompanies] ${response.status}")
        }
        return response.body()
    }

    override suspend fun getMe() {
        try {
            val response = UsersApi(userUrl, http.client).me()
            if (!response.success) {
                log.e { "[getMe] ${response.status}" }
                return
            }
            users = listOf(response.body())
        } catch (e: Exception) {
            log.e(e) { "[getMe] ${e.message}" }
        }
    }

    override suspend fun createCandidate(): String {
        val response = http.client.post("$url/candidates")
        if (!response.status.isSuccess()) {
            error("[createCandidate] ${response.status}: ${response.bodyAsText()}")
        }
        return response.bodyAsText()
    }

    override suspend fun createCandidateName(candidateId: String, firstName: String, lastName: String) {
        val response = http.client.post("$url/candidates/$candidateId/name") {
            contentType(ContentType.Application.Json)
            setBody(
                buildJsonObject {
                    put("first_name", firstName)
                    put("last_name", lastName)
                },
            )
        }
        if (!response.status.isSuccess()) {
            error("[createCandidateName] ${response.status}: ${response.bodyAsText()}")
        }
    }

    override suspend fun getCandidateName(candidateId: String): CandidateName {
        val response = http.client.get("$url/candidates/$candidateId/name")
        if (!response.status.isSuccess()) {
            error("[getCandidateName] ${response.status}: ${response.bodyAsText()}")
        }
        return response.body()
    }

    override suspend fun getShiftsNearby(postcode: String, min: Int, max: Int): String {
        val response = ShiftsApi(url, http.client).nearby(postcode, min, max)
        if (!response.success) {
            log.e { "[getShiftsNearby] ${response.status}" }
            error("[getShiftsNearby] ${response.status}")
        }
        return response.body()
    }

    override suspend fun createServiceUser(firstName: String, lastName: String): User {
        val response = UsersApi(userUrl, http.client).serviceUsers_0(UserPostServiceUser(firstName, lastName))
        if (!response.success) {
            log.e { "[createServiceUser] ${response.status}" }
            error("[createServiceUser] ${response.status}")
        }
        return response.body()
    }

    override suspend fun getUser(id: String): User {
        val response = UsersApi(userUrl, http.client).id(id)
        if (!response.success) {
            log.e { "[getUser] ${response.status}" }
            error("[getUser] ${response.status}")
        }
        return response.body()
    }

    override suspend fun listServiceUserShifts(id: String): List<Shift> {
        val response = ShiftsApi(url, http.client).serviceUser(id)
        if (!response.success) {
            log.e { "[listServiceUserShifts] ${response.status}" }
            error("[listServiceUserShifts] ${response.status}")
        }
        return response.body()
    }

    override suspend fun getShift(id: String): Shift {
        val response = ShiftsApi(url, http.client).id(id)
        if (!response.success) {
            log.e { "[getShift] ${response.status}" }
            error("[getShift] ${response.status}")
        }
        return response.body()
    }

    override suspend fun updateShiftRule(id: String, shiftPutRule: ShiftPutRule): Shift {
        val response = ShiftsApi(url, http.client).rule(id, shiftPutRule)
        if (!response.success) {
            log.e { "[updateShiftRule] ${response.status}" }
            error("[updateShiftRule] ${response.status}")
        }
        return response.body()
    }
}
