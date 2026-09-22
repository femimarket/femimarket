package market.femi.services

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
import market.femi.care.apis.CareApi
import market.femi.care.apis.RotaApi
import market.femi.care.apis.ShiftsApi
import market.femi.user.apis.UsersApi
import kotlinx.datetime.LocalDate
import market.femi.care.models.CareGetRota
import market.femi.care.models.Rota
import market.femi.care.models.RotaCreate
import market.femi.care.models.Shift
import market.femi.care.models.ShiftRota
import market.femi.care.models.ShiftUpdateRule
import market.femi.user.models.User
import market.femi.user.models.UserCreateServiceUser
import market.femi.user.models.UserUpdateDateOfBirth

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
    suspend fun getUser(id: Long): User
    suspend fun updateDateOfBirth(id: Long, dateOfBirth: LocalDate): User
    suspend fun listServiceUsers(): List<User>
    suspend fun listServiceUserShifts(id: Long): List<Shift>
    suspend fun rota(): List<ShiftRota>
    suspend fun getRota(): List<CareGetRota>
    suspend fun createRota(rotaCreate: RotaCreate): Rota
    suspend fun getShift(id: Long): Shift
    suspend fun updateShiftRule(id: Long, shiftUpdateRule: ShiftUpdateRule): Shift
    suspend fun listStaffs(): List<User>
    suspend fun listCandidates(): List<User>
    suspend fun listCompanies(): List<User>
}

fun createRealCareService(kv: KvService, http: HttpService): CareService = RealOpenApiCareService(kv, http)

class RealOpenApiCareService(
    private val kv: KvService,
    private val http: HttpService,
    private val log: LogService=createRealLogService("RealOpenApiCareService"),
    private val url: String = "${kv.apiUrl}/api/care",
    private val userUrl: String = "${kv.apiUrl}/api/user"
) : CareService {

    override suspend fun updateDateOfBirth(id: Long, dateOfBirth: LocalDate): User {
        val response = UsersApi(userUrl, http.client).updateDateOfBirth(id, UserUpdateDateOfBirth(dateOfBirth, "!REPLACE_ME!"))
        if (!response.success) {
            log.e { "[updateDateOfBirth] ${response.status}" }
            error("[updateDateOfBirth] ${response.status}")
        }
        return response.body()
    }

    override suspend fun listServiceUsers(): List<User> {
        val response = UsersApi(userUrl, http.client).listServiceUsers()
        if (!response.success) {
            log.e { "[listServiceUsers] ${response.status}" }
            error("[listServiceUsers] ${response.status}")
        }
        return response.body()
    }

    override suspend fun listStaffs(): List<User> {
        val response = UsersApi(userUrl, http.client).listStaffs()
        if (!response.success) {
            log.e { "[listStaffs] ${response.status}" }
            error("[listStaffs] ${response.status}")
        }
        return response.body()
    }

    override suspend fun listCandidates(): List<User> {
        val response = UsersApi(userUrl, http.client).listCandidates()
        if (!response.success) {
            log.e { "[listCandidates] ${response.status}" }
            error("[listCandidates] ${response.status}")
        }
        return response.body()
    }

    override suspend fun listCompanies(): List<User> {
        val response = UsersApi(userUrl, http.client).listCompanies()
        if (!response.success) {
            log.e { "[listCompanies] ${response.status}" }
            error("[listCompanies] ${response.status}")
        }
        return response.body()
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
        val response = ShiftsApi(url, http.client).listNearbyShifts(postcode, min, max)
        if (!response.success) {
            log.e { "[getShiftsNearby] ${response.status}" }
            error("[getShiftsNearby] ${response.status}")
        }
        return response.body()
    }

    override suspend fun createServiceUser(firstName: String, lastName: String): User {
        val response = UsersApi(userUrl, http.client).createServiceUser(UserCreateServiceUser(firstName, lastName))
        if (!response.success) {
            log.e { "[createServiceUser] ${response.status}" }
            error("[createServiceUser] ${response.status}")
        }
        return response.body()
    }

    override suspend fun getUser(id: Long): User {
        val response = UsersApi(userUrl, http.client).getUser(id)
        if (!response.success) {
            log.e { "[getUser] ${response.status}" }
            error("[getUser] ${response.status}")
        }
        return response.body()
    }

    override suspend fun listServiceUserShifts(id: Long): List<Shift> {
        val response = ShiftsApi(url, http.client).listServiceUserShifts(id)
        if (!response.success) {
            log.e { "[listServiceUserShifts] ${response.status}" }
            error("[listServiceUserShifts] ${response.status}")
        }
        return response.body()
    }

    override suspend fun rota(): List<ShiftRota> {
        val response = ShiftsApi(url, http.client).getRota()
        if (!response.success) {
            log.e { "[rota] ${response.status}" }
            error("[rota] ${response.status}")
        }
        return response.body()
    }

    override suspend fun getRota(): List<CareGetRota> {
        val response = CareApi(url, http.client).getRota()
        if (!response.success) {
            log.e { "[getRota] ${response.status}" }
            error("[getRota] ${response.status}")
        }
        return response.body()
    }

    override suspend fun createRota(rotaCreate: RotaCreate): Rota {
        val response = RotaApi(url, http.client).create(rotaCreate)
        if (!response.success) {
            log.e { "[createRota] ${response.status}" }
            error("[createRota] ${response.status}")
        }
        return response.body()
    }

    override suspend fun getShift(id: Long): Shift {
        val response = ShiftsApi(url, http.client).getShift(id)
        if (!response.success) {
            log.e { "[getShift] ${response.status}" }
            error("[getShift] ${response.status}")
        }
        return response.body()
    }

    override suspend fun updateShiftRule(id: Long, shiftUpdateRule: ShiftUpdateRule): Shift {
        val response = ShiftsApi(url, http.client).updateRule(id, shiftUpdateRule)
        if (!response.success) {
            log.e { "[updateShiftRule] ${response.status}" }
            error("[updateShiftRule] ${response.status}")
        }
        return response.body()
    }
}
