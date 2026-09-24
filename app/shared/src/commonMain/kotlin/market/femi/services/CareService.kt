package market.femi.services

import io.ktor.client.call.body
import io.ktor.client.request.get
import io.ktor.client.request.post
import io.ktor.client.request.setBody
import io.ktor.client.statement.bodyAsText
import io.ktor.client.statement.readRawBytes
import io.ktor.http.ContentType
import io.ktor.http.contentType
import io.ktor.http.isSuccess
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import market.femi.models.AssignedToRef
import market.femi.models.CareListAssignedToRef
import market.femi.models.CareListRotaRef
import market.femi.models.CareListHolidayRef
import market.femi.models.CareListShiftRef
import market.femi.models.CareListWeightRef
import market.femi.models.CareListWhitelistRef
import market.femi.models.CareListWhitelistsRef
import market.femi.models.RotaRef
import market.femi.models.WhitelistRef
import market.femi.models.CareCreateRotaRef
import market.femi.models.CareGetMyRotaRef
import market.femi.models.CareGetRotaRef
import market.femi.models.CareUpdateShiftRuleRef
import market.femi.models.CareUpdateShiftStatusRef
import market.femi.models.writeLongLe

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
    suspend fun assignShifts(rotaId: Long, shifts: CareListShiftRef): RotaRef
    suspend fun assignedTo(id: Long): AssignedToRef
    suspend fun createRota(note: String): RotaRef
    suspend fun getMyRota(): CareGetMyRotaRef
    suspend fun getRota(): CareGetRotaRef
    suspend fun getShift(id: Long): CareListShiftRef
    suspend fun getWhitelists(): WhitelistRef
    suspend fun listAssignedTos(): AssignedToRef
    suspend fun listAssignedTo(): CareListAssignedToRef
    suspend fun listNearbyShifts(postcode: String, min: Int, max: Int): String
    suspend fun listNearbyShift(postcode: String, min: Int, max: Int): String
    suspend fun listServiceUserShift(id: Long): CareListShiftRef
    suspend fun listRota(): CareListRotaRef
    suspend fun listShift(): CareListShiftRef
    suspend fun listWhitelists(): CareListWhitelistsRef
    suspend fun listWhitelist(): CareListWhitelistRef
    suspend fun listHoliday(): CareListHolidayRef
    suspend fun listWeight(): CareListWeightRef
    suspend fun listServiceUserShifts(id: Long): CareListShiftRef
    suspend fun listShifts(): CareListShiftRef
    suspend fun rota(): CareGetMyRotaRef
    suspend fun solveRota(availability: List<UByte>): CareListShiftRef
    suspend fun updateShiftStatus(id: Long, status: UByte, reason: String): CareListShiftRef
    suspend fun updateShiftRule(
        id: Long,
        status: UByte,
        shiftType: UByte?,
        earliestStart: UInt?,
        latestStart: UInt?,
        idealStart: UInt?,
        permissionedFrom: UInt?,
        permissionedTo: UInt?,
        durationMins: Int?,
        maxLateMins: Int?,
        weight: Int,
        maxEarlyLeaveMin: Int,
        staffsEarlyLeaveCount: Int,
        gender: UByte?,
        staffsRequired: Int,
        reason: String,
    ): CareListShiftRef
}

fun createRealCareService(kv: KvService, http: HttpService): CareService = RealCareService(kv, http)

class RealCareService(
    private val kv: KvService,
    private val http: HttpService,
    private val log: LogService = createRealLogService("RealCareService"),
    private val url: String = "${kv.apiUrl}/api/care",
) : CareService {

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

    override suspend fun assignShifts(rotaId: Long, shifts: CareListShiftRef): RotaRef {
        val body = ByteArray(8 + shifts.bytes.size)
        body.writeLongLe(0, rotaId)
        shifts.bytes.copyInto(body, 8)
        val response = http.client.post("$url/assign-shifts") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[assignShifts] ${response.status}" }
            error("[assignShifts] ${response.status}")
        }
        return RotaRef(response.readRawBytes())
    }

    override suspend fun assignedTo(id: Long): AssignedToRef {
        val response = http.client.post("$url/assigned-to") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(8).apply { writeLongLe(0, id) })
        }
        if (!response.status.isSuccess()) {
            log.e { "[assignedTo] ${response.status}" }
            error("[assignedTo] ${response.status}")
        }
        return AssignedToRef(response.readRawBytes())
    }

    override suspend fun createRota(note: String): RotaRef {
        val response = http.client.post("$url/create-rota") {
            contentType(ContentType.Application.OctetStream)
            setBody(CareCreateRotaRef().apply { populate(note) }.bytes)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createRota] ${response.status}" }
            error("[createRota] ${response.status}")
        }
        return RotaRef(response.readRawBytes())
    }

    override suspend fun getMyRota(): CareGetMyRotaRef {
        val response = http.client.get("$url/get-my-rota")
        if (!response.status.isSuccess()) {
            log.e { "[getMyRota] ${response.status}" }
            error("[getMyRota] ${response.status}")
        }
        return CareGetMyRotaRef(response.readRawBytes())
    }

    override suspend fun getRota(): CareGetRotaRef {
        val response = http.client.get("$url/get-rota")
        if (!response.status.isSuccess()) {
            log.e { "[getRota] ${response.status}" }
            error("[getRota] ${response.status}")
        }
        return CareGetRotaRef(response.readRawBytes())
    }

    override suspend fun getShift(id: Long): CareListShiftRef {
        val response = http.client.post("$url/get-shift") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(8).apply { writeLongLe(0, id) })
        }
        if (!response.status.isSuccess()) {
            log.e { "[getShift] ${response.status}" }
            error("[getShift] ${response.status}")
        }
        return CareListShiftRef(response.readRawBytes())
    }

    override suspend fun getWhitelists(): WhitelistRef {
        val response = http.client.get("$url/get-whitelists")
        if (!response.status.isSuccess()) {
            log.e { "[getWhitelists] ${response.status}" }
            error("[getWhitelists] ${response.status}")
        }
        return WhitelistRef(response.readRawBytes())
    }

    override suspend fun listNearbyShifts(postcode: String, min: Int, max: Int): String {
        val response = http.client.get("$url/shifts/list-nearby-shifts/$postcode/$min/$max")
        if (!response.status.isSuccess()) {
            log.e { "[listNearbyShifts] ${response.status}" }
            error("[listNearbyShifts] ${response.status}")
        }
        return response.bodyAsText()
    }

    override suspend fun listServiceUserShifts(id: Long): CareListShiftRef {
        val response = http.client.post("$url/list-service-user-shifts") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(8).apply { writeLongLe(0, id) })
        }
        if (!response.status.isSuccess()) {
            log.e { "[listServiceUserShifts] ${response.status}" }
            error("[listServiceUserShifts] ${response.status}")
        }
        return CareListShiftRef(response.readRawBytes())
    }

    override suspend fun listAssignedTos(): AssignedToRef {
        val response = http.client.get("$url/list-assigned-tos")
        if (!response.status.isSuccess()) {
            log.e { "[listAssignedTos] ${response.status}" }
            error("[listAssignedTos] ${response.status}")
        }
        return AssignedToRef(response.readRawBytes())
    }

    override suspend fun listAssignedTo(): CareListAssignedToRef {
        val response = http.client.get("$url/list-assigned-to")
        if (!response.status.isSuccess()) {
            log.e { "[listAssignedTo] ${response.status}" }
            error("[listAssignedTo] ${response.status}")
        }
        return CareListAssignedToRef(response.readRawBytes())
    }

    override suspend fun listNearbyShift(postcode: String, min: Int, max: Int): String {
        val response = http.client.get("$url/shifts/list-nearby-shifts/$postcode/$min/$max")
        if (!response.status.isSuccess()) {
            log.e { "[listNearbyShift] ${response.status}" }
            error("[listNearbyShift] ${response.status}")
        }
        return response.bodyAsText()
    }

    override suspend fun listServiceUserShift(id: Long): CareListShiftRef {
        val response = http.client.post("$url/list-service-user-shift") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(8).apply { writeLongLe(0, id) })
        }
        if (!response.status.isSuccess()) {
            log.e { "[listServiceUserShift] ${response.status}" }
            error("[listServiceUserShift] ${response.status}")
        }
        return CareListShiftRef(response.readRawBytes())
    }

    override suspend fun listRota(): CareListRotaRef {
        val response = http.client.get("$url/list-rota")
        if (!response.status.isSuccess()) {
            log.e { "[listRota] ${response.status}" }
            error("[listRota] ${response.status}")
        }
        return CareListRotaRef(response.readRawBytes())
    }

    override suspend fun listShift(): CareListShiftRef {
        val response = http.client.get("$url/list-shift")
        if (!response.status.isSuccess()) {
            log.e { "[listShift] ${response.status}" }
            error("[listShift] ${response.status}")
        }
        return CareListShiftRef(response.readRawBytes())
    }

    override suspend fun listWhitelists(): CareListWhitelistsRef {
        val response = http.client.get("$url/list-whitelists")
        if (!response.status.isSuccess()) {
            log.e { "[listWhitelists] ${response.status}" }
            error("[listWhitelists] ${response.status}")
        }
        return CareListWhitelistsRef(response.readRawBytes())
    }

    override suspend fun listWhitelist(): CareListWhitelistRef {
        val response = http.client.get("$url/list-whitelist")
        if (!response.status.isSuccess()) {
            log.e { "[listWhitelist] ${response.status}" }
            error("[listWhitelist] ${response.status}")
        }
        return CareListWhitelistRef(response.readRawBytes())
    }

    override suspend fun listHoliday(): CareListHolidayRef {
        val response = http.client.get("$url/list-holiday")
        if (!response.status.isSuccess()) {
            log.e { "[listHoliday] ${response.status}" }
            error("[listHoliday] ${response.status}")
        }
        return CareListHolidayRef(response.readRawBytes())
    }

    override suspend fun listWeight(): CareListWeightRef {
        val response = http.client.get("$url/list-weight")
        if (!response.status.isSuccess()) {
            log.e { "[listWeight] ${response.status}" }
            error("[listWeight] ${response.status}")
        }
        return CareListWeightRef(response.readRawBytes())
    }

    override suspend fun listShifts(): CareListShiftRef {
        val response = http.client.get("$url/list-shifts")
        if (!response.status.isSuccess()) {
            log.e { "[listShifts] ${response.status}" }
            error("[listShifts] ${response.status}")
        }
        return CareListShiftRef(response.readRawBytes())
    }

    override suspend fun rota(): CareGetMyRotaRef {
        val response = http.client.get("$url/shifts/get-rota")
        if (!response.status.isSuccess()) {
            log.e { "[rota] ${response.status}" }
            error("[rota] ${response.status}")
        }
        return CareGetMyRotaRef(response.readRawBytes())
    }

    override suspend fun solveRota(availability: List<UByte>): CareListShiftRef {
        val response = http.client.post("$url/solve-rota") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(availability.size) { availability[it].toByte() })
        }
        if (!response.status.isSuccess()) {
            log.e { "[solveRota] ${response.status}" }
            error("[solveRota] ${response.status}")
        }
        return CareListShiftRef(response.readRawBytes())
    }

    override suspend fun updateShiftStatus(id: Long, status: UByte, reason: String): CareListShiftRef {
        val response = http.client.post("$url/update-shift-status") {
            contentType(ContentType.Application.OctetStream)
            setBody(CareUpdateShiftStatusRef().apply { populate(id.toULong(), status, reason) }.bytes)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateShiftStatus] ${response.status}" }
            error("[updateShiftStatus] ${response.status}")
        }
        return CareListShiftRef(response.readRawBytes())
    }

    override suspend fun updateShiftRule(
        id: Long,
        status: UByte,
        shiftType: UByte?,
        earliestStart: UInt?,
        latestStart: UInt?,
        idealStart: UInt?,
        permissionedFrom: UInt?,
        permissionedTo: UInt?,
        durationMins: Int?,
        maxLateMins: Int?,
        weight: Int,
        maxEarlyLeaveMin: Int,
        staffsEarlyLeaveCount: Int,
        gender: UByte?,
        staffsRequired: Int,
        reason: String,
    ): CareListShiftRef {
        val response = http.client.post("$url/update-shift-rule") {
            contentType(ContentType.Application.OctetStream)
            setBody(
                CareUpdateShiftRuleRef().apply {
                    populate(
                        id.toULong(),
                        status,
                        shiftType,
                        earliestStart,
                        latestStart,
                        idealStart,
                        permissionedFrom,
                        permissionedTo,
                        durationMins,
                        maxLateMins,
                        weight,
                        maxEarlyLeaveMin,
                        staffsEarlyLeaveCount,
                        gender,
                        staffsRequired,
                        reason,
                    )
                }.bytes,
            )
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateShiftRule] ${response.status}" }
            error("[updateShiftRule] ${response.status}")
        }
        return CareListShiftRef(response.readRawBytes())
    }
}
