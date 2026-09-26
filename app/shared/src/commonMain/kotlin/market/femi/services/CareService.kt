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
import market.femi.models.CareListRotaShiftRef
import market.femi.models.CareListMyRotaShiftRef
import market.femi.models.CareListRotaRef
import market.femi.models.CareListHolidayRef
import market.femi.models.CareListNearbyShiftRef
import market.femi.models.CareListShiftRef
import market.femi.models.CareListWeightRef
import market.femi.models.CareListWhitelistRef
import market.femi.models.CareListWhitelistsRef
import market.femi.models.RotaRef
import market.femi.models.WhitelistRef
import market.femi.models.CareCreateRotaRef
import market.femi.models.CareGetMyRotaRef
import market.femi.models.CareGetRotaRef
import market.femi.models.CareGetRotaShiftRef
import market.femi.models.CareGetOrgRotaShiftsRef
import market.femi.models.CareGetOrgShiftsRef
import market.femi.models.CareGetOrgWhitelistsRef
import market.femi.models.CareGetServiceUserShiftsRef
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
    suspend fun createRota(note: String): CareListRotaRef
    suspend fun getRota(): CareGetRotaRef
    suspend fun getRotaShift(assignedToId: Long): CareListRotaShiftRef
    suspend fun getShift(shiftId: Long): CareListShiftRef
    suspend fun listMyRotaShift(): CareListMyRotaShiftRef
    suspend fun listNearbyShift(postcode: String, min: Int, max: Int): String
    suspend fun listOrgRotaShift(orgId: Long): CareListRotaShiftRef
    suspend fun listOrgShift(orgId: Long): CareListShiftRef
    suspend fun listOrgWhitelist(orgId: Long): CareListWhitelistRef
    suspend fun listServiceUserShift(serviceUserId: Long): CareListShiftRef
    suspend fun solveRota(availability: ByteArray): CareListShiftRef
    suspend fun updateShiftRule(
        id: Long,
        earliestStart: UShort,
        latestStart: UShort,
        idealStart: UShort,
        permissionedFrom: UShort,
        permissionedTo: UShort,
        durationMins: UShort,
        maxLateMins: UByte,
        weight: UByte,
        maxEarlyLeaveMin: UByte,
        staffsEarlyLeaveCount: UByte,
        staffsRequired: UByte,
        availability: UByte,
        shiftType: UByte,
        gender: UByte,
    ): CareListShiftRef
    suspend fun listRotaShift(): CareListRotaShiftRef
    suspend fun listRota(): CareListRotaRef
    suspend fun listShift(): CareListShiftRef
    suspend fun listWhitelist(): CareListWhitelistRef
    suspend fun listHoliday(): CareListHolidayRef
    suspend fun listWeight(): CareListWeightRef
    }

fun createRealCareService(kv: KvService, http: HttpService): CareService = RealCareService(kv, http)

class RealCareService(
    private val kv: KvService,
    private val http: HttpService,
    private val log: LogService = createRealLogService("RealCareService"),
    private val url: String = "${kv.apiUrl}/api/care",
) : CareService {

    override suspend fun createRota(note: String): CareListRotaRef {
        val response = http.client.post("$url/create-rota") {
            contentType(ContentType.Application.OctetStream)
            setBody(CareCreateRotaRef().apply { populate(note) }.bytes)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createRota] ${response.status}" }
            error("[createRota] ${response.status}")
        }
        return CareListRotaRef(response.readRawBytes())
    }

    override suspend fun getRota(): CareGetRotaRef {
        val response = http.client.get("$url/get-rota")
        if (!response.status.isSuccess()) {
            log.e { "[getRota] ${response.status}" }
            error("[getRota] ${response.status}")
        }
        return CareGetRotaRef(response.readRawBytes())
    }

    override suspend fun getRotaShift(assignedToId: Long): CareListRotaShiftRef {
        val response = http.client.get("$url/get-rota-shift/$assignedToId")
        if (!response.status.isSuccess()) {
            log.e { "[getRotaShift] ${response.status}" }
            error("[getRotaShift] ${response.status}")
        }
        return CareListRotaShiftRef(response.readRawBytes())
    }

    override suspend fun getShift(shiftId: Long): CareListShiftRef {
        val response = http.client.get("$url/get-shift/$shiftId")
        if (!response.status.isSuccess()) {
            log.e { "[getShift] ${response.status}" }
            error("[getShift] ${response.status}")
        }
        return CareListShiftRef(response.readRawBytes())
    }

    override suspend fun listMyRotaShift(): CareListMyRotaShiftRef {
        val response = http.client.get("$url/list-my-rota-shift")
        if (!response.status.isSuccess()) {
            log.e { "[listMyRotaShift] ${response.status}" }
            error("[listMyRotaShift] ${response.status}")
        }
        return CareListMyRotaShiftRef(response.readRawBytes())
    }

    override suspend fun listNearbyShift(postcode: String, min: Int, max: Int): String {
        val response = http.client.post("$url/list-nearby-shift") {
            contentType(ContentType.Application.OctetStream)
            setBody(CareListNearbyShiftRef().apply { populate(0uL, min.toUInt(), max.toUInt(), postcode) }.bytes)
        }
        if (!response.status.isSuccess()) {
            log.e { "[listNearbyShift] ${response.status}" }
            error("[listNearbyShift] ${response.status}")
        }
        return response.bodyAsText()
    }

    override suspend fun listOrgRotaShift(orgId: Long): CareListRotaShiftRef {
        val response = http.client.get("$url/list-org-rota-shift/$orgId")
        if (!response.status.isSuccess()) {
            log.e { "[listOrgRotaShift] ${response.status}" }
            error("[listOrgRotaShift] ${response.status}")
        }
        return CareListRotaShiftRef(response.readRawBytes())
    }

    override suspend fun listOrgShift(orgId: Long): CareListShiftRef {
        val response = http.client.get("$url/list-org-shift/$orgId")
        if (!response.status.isSuccess()) {
            log.e { "[listOrgShift] ${response.status}" }
            error("[listOrgShift] ${response.status}")
        }
        return CareListShiftRef(response.readRawBytes())
    }

    override suspend fun listOrgWhitelist(orgId: Long): CareListWhitelistRef {
        val response = http.client.get("$url/list-org-whitelist/$orgId")
        if (!response.status.isSuccess()) {
            log.e { "[listOrgWhitelist] ${response.status}" }
            error("[listOrgWhitelist] ${response.status}")
        }
        return CareListWhitelistRef(response.readRawBytes())
    }

    override suspend fun listServiceUserShift(serviceUserId: Long): CareListShiftRef {
        val response = http.client.get("$url/list-service-user-shift/$serviceUserId")
        if (!response.status.isSuccess()) {
            log.e { "[listServiceUserShift] ${response.status}" }
            error("[listServiceUserShift] ${response.status}")
        }
        return CareListShiftRef(response.readRawBytes())
    }

    override suspend fun solveRota(availability: ByteArray): CareListShiftRef {
        val response = http.client.post("$url/solve-rota") {
            contentType(ContentType.Application.OctetStream)
            setBody(availability)
        }
        if (!response.status.isSuccess()) {
            log.e { "[solveRota] ${response.status}" }
            error("[solveRota] ${response.status}")
        }
        return CareListShiftRef(response.readRawBytes())
    }

    override suspend fun updateShiftRule(
        id: Long,
        earliestStart: UShort,
        latestStart: UShort,
        idealStart: UShort,
        permissionedFrom: UShort,
        permissionedTo: UShort,
        durationMins: UShort,
        maxLateMins: UByte,
        weight: UByte,
        maxEarlyLeaveMin: UByte,
        staffsEarlyLeaveCount: UByte,
        staffsRequired: UByte,
        availability: UByte,
        shiftType: UByte,
        gender: UByte,
    ): CareListShiftRef {
        val response = http.client.post("$url/update-shift-rule") {
            contentType(ContentType.Application.OctetStream)
            setBody(
                CareUpdateShiftRuleRef().apply {
                    populate(
                        id.toULong(),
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
                        staffsRequired,
                        availability,
                        shiftType,
                        gender,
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

    override suspend fun listRotaShift(): CareListRotaShiftRef {
        val response = http.client.get("$url/list-rota-shift")
        if (!response.status.isSuccess()) {
            log.e { "[listRotaShift] ${response.status}" }
            error("[listRotaShift] ${response.status}")
        }
        return CareListRotaShiftRef(response.readRawBytes())
    }

    }
