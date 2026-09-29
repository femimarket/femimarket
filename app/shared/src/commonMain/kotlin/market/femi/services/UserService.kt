package market.femi.services

import io.ktor.client.request.get
import io.ktor.client.request.header
import io.ktor.client.request.patch
import io.ktor.client.request.post
import io.ktor.client.request.put
import io.ktor.client.request.setBody
import io.ktor.client.statement.readRawBytes
import io.ktor.http.ContentType
import io.ktor.http.contentType
import io.ktor.http.isSuccess
import market.femi.models.UserListAddressRef
import market.femi.models.UserListIdRef
import market.femi.models.UserListMetaRef
import market.femi.models.UserListOrgLinkRef
import market.femi.models.UserListOrgRef
import market.femi.models.UserListPersonalRef
import market.femi.models.writeLongLe
import market.femi.models.writeShortLe
import market.femi.models.writeText

interface UserService {
    object ListOrg {
        const val OPS_ID_EQ: ULong = 0x1uL
        const val OPS_ID_GT: ULong = 0x2uL
        const val OPS_ID_GTE: ULong = 0x3uL
        const val OPS_ID_LT: ULong = 0x4uL
        const val OPS_ID_LTE: ULong = 0x5uL
        const val OPS_NAME_EQ: ULong = 0x8uL
        const val OPS_NAME_STARTS_WITH: ULong = 0x30uL
        const val OPS_NAME_CONTAINS: ULong = 0x38uL
    }
    suspend fun listOrg(
        id: Long = 0,
        name: String = "",
        ops: ULong = 0uL,
    ): UserListOrgRef
    suspend fun createListOrg(
        name: String,
    ): UserListOrgRef
    suspend fun updateListOrg(
        id: Long,
        name: String,
    )
    suspend fun patchListOrgName(
        id: Long,
        name: String,
    )
    object ListId {
        const val OPS_ID_EQ: ULong = 0x1uL
        const val OPS_ID_GT: ULong = 0x2uL
        const val OPS_ID_GTE: ULong = 0x3uL
        const val OPS_ID_LT: ULong = 0x4uL
        const val OPS_ID_LTE: ULong = 0x5uL
        const val OPS_USER_TYPE_EQ: ULong = 0x8uL
        const val OPS_USER_TYPE_GT: ULong = 0x10uL
        const val OPS_USER_TYPE_GTE: ULong = 0x18uL
        const val OPS_USER_TYPE_LT: ULong = 0x20uL
        const val OPS_USER_TYPE_LTE: ULong = 0x28uL
        const val OPS_PASSWORD_EQ: ULong = 0x40uL
        const val OPS_PASSWORD_STARTS_WITH: ULong = 0x180uL
        const val OPS_PASSWORD_CONTAINS: ULong = 0x1C0uL
    }
    suspend fun listId(
        id: Long = 0,
        userType: UByte = 0u,
        password: String = "",
        ops: ULong = 0uL,
    ): UserListIdRef
    suspend fun createListId(
        userType: UByte,
        password: String,
    ): UserListIdRef
    suspend fun updateListId(
        id: Long,
        userType: UByte,
        password: String,
    )
    suspend fun patchListIdUserType(
        id: Long,
        userType: UByte,
    )
    suspend fun patchListIdPassword(
        id: Long,
        password: String,
    )
    object ListOrgLink {
        const val OPS_ID_EQ: ULong = 0x1uL
        const val OPS_ID_GT: ULong = 0x2uL
        const val OPS_ID_GTE: ULong = 0x3uL
        const val OPS_ID_LT: ULong = 0x4uL
        const val OPS_ID_LTE: ULong = 0x5uL
        const val OPS_ORG_ID_EQ: ULong = 0x8uL
        const val OPS_ORG_ID_GT: ULong = 0x10uL
        const val OPS_ORG_ID_GTE: ULong = 0x18uL
        const val OPS_ORG_ID_LT: ULong = 0x20uL
        const val OPS_ORG_ID_LTE: ULong = 0x28uL
        const val OPS_B_ID_EQ: ULong = 0x40uL
        const val OPS_B_ID_GT: ULong = 0x80uL
        const val OPS_B_ID_GTE: ULong = 0xC0uL
        const val OPS_B_ID_LT: ULong = 0x100uL
        const val OPS_B_ID_LTE: ULong = 0x140uL
        const val OPS_B_KIND_EQ: ULong = 0x200uL
        const val OPS_B_KIND_GT: ULong = 0x400uL
        const val OPS_B_KIND_GTE: ULong = 0x600uL
        const val OPS_B_KIND_LT: ULong = 0x800uL
        const val OPS_B_KIND_LTE: ULong = 0xA00uL
    }
    suspend fun listOrgLink(
        id: Long = 0,
        orgId: Long = 0,
        bId: Long = 0,
        bKind: UByte = 0u,
        ops: ULong = 0uL,
    ): UserListOrgLinkRef
    suspend fun createListOrgLink(
        orgId: Long,
        bId: Long,
        bKind: UByte,
    ): UserListOrgLinkRef
    suspend fun updateListOrgLink(
        id: Long,
        orgId: Long,
        bId: Long,
        bKind: UByte,
    )
    suspend fun patchListOrgLinkOrgId(
        id: Long,
        orgId: Long,
    )
    suspend fun patchListOrgLinkBId(
        id: Long,
        bId: Long,
    )
    suspend fun patchListOrgLinkBKind(
        id: Long,
        bKind: UByte,
    )
    object ListPersonal {
        const val OPS_ID_EQ: ULong = 0x1uL
        const val OPS_ID_GT: ULong = 0x2uL
        const val OPS_ID_GTE: ULong = 0x3uL
        const val OPS_ID_LT: ULong = 0x4uL
        const val OPS_ID_LTE: ULong = 0x5uL
        const val OPS_USER_ID_EQ: ULong = 0x8uL
        const val OPS_USER_ID_GT: ULong = 0x10uL
        const val OPS_USER_ID_GTE: ULong = 0x18uL
        const val OPS_USER_ID_LT: ULong = 0x20uL
        const val OPS_USER_ID_LTE: ULong = 0x28uL
        const val OPS_DATE_OF_BIRTH_EQ: ULong = 0x40uL
        const val OPS_DATE_OF_BIRTH_GT: ULong = 0x80uL
        const val OPS_DATE_OF_BIRTH_GTE: ULong = 0xC0uL
        const val OPS_DATE_OF_BIRTH_LT: ULong = 0x100uL
        const val OPS_DATE_OF_BIRTH_LTE: ULong = 0x140uL
        const val OPS_GENDER_EQ: ULong = 0x200uL
        const val OPS_GENDER_GT: ULong = 0x400uL
        const val OPS_GENDER_GTE: ULong = 0x600uL
        const val OPS_GENDER_LT: ULong = 0x800uL
        const val OPS_GENDER_LTE: ULong = 0xA00uL
        const val OPS_FIRST_NAME_EQ: ULong = 0x1000uL
        const val OPS_FIRST_NAME_STARTS_WITH: ULong = 0x6000uL
        const val OPS_FIRST_NAME_CONTAINS: ULong = 0x7000uL
        const val OPS_LAST_NAME_EQ: ULong = 0x8000uL
        const val OPS_LAST_NAME_STARTS_WITH: ULong = 0x30000uL
        const val OPS_LAST_NAME_CONTAINS: ULong = 0x38000uL
    }
    suspend fun listPersonal(
        id: Long = 0,
        userId: Long = 0,
        dateOfBirth: UShort = 0u,
        gender: UByte = 0u,
        firstName: String = "",
        lastName: String = "",
        ops: ULong = 0uL,
    ): UserListPersonalRef
    suspend fun createListPersonal(
        userId: Long,
        dateOfBirth: UShort,
        gender: UByte,
        firstName: String,
        lastName: String,
    ): UserListPersonalRef
    suspend fun updateListPersonal(
        id: Long,
        userId: Long,
        dateOfBirth: UShort,
        gender: UByte,
        firstName: String,
        lastName: String,
    )
    suspend fun patchListPersonalUserId(
        id: Long,
        userId: Long,
    )
    suspend fun patchListPersonalDateOfBirth(
        id: Long,
        dateOfBirth: UShort,
    )
    suspend fun patchListPersonalGender(
        id: Long,
        gender: UByte,
    )
    suspend fun patchListPersonalFirstName(
        id: Long,
        firstName: String,
    )
    suspend fun patchListPersonalLastName(
        id: Long,
        lastName: String,
    )
    object ListMeta {
        const val OPS_ID_EQ: ULong = 0x1uL
        const val OPS_ID_GT: ULong = 0x2uL
        const val OPS_ID_GTE: ULong = 0x3uL
        const val OPS_ID_LT: ULong = 0x4uL
        const val OPS_ID_LTE: ULong = 0x5uL
        const val OPS_USER_ID_EQ: ULong = 0x8uL
        const val OPS_USER_ID_GT: ULong = 0x10uL
        const val OPS_USER_ID_GTE: ULong = 0x18uL
        const val OPS_USER_ID_LT: ULong = 0x20uL
        const val OPS_USER_ID_LTE: ULong = 0x28uL
        const val OPS_AVAILABILITY_EQ: ULong = 0x40uL
        const val OPS_AVAILABILITY_GT: ULong = 0x80uL
        const val OPS_AVAILABILITY_GTE: ULong = 0xC0uL
        const val OPS_AVAILABILITY_LT: ULong = 0x100uL
        const val OPS_AVAILABILITY_LTE: ULong = 0x140uL
        const val OPS_BREAK_MINS_EQ: ULong = 0x200uL
        const val OPS_BREAK_MINS_GT: ULong = 0x400uL
        const val OPS_BREAK_MINS_GTE: ULong = 0x600uL
        const val OPS_BREAK_MINS_LT: ULong = 0x800uL
        const val OPS_BREAK_MINS_LTE: ULong = 0xA00uL
        const val OPS_BREAK_REQUIRED_AFTER_MINS_EQ: ULong = 0x1000uL
        const val OPS_BREAK_REQUIRED_AFTER_MINS_GT: ULong = 0x2000uL
        const val OPS_BREAK_REQUIRED_AFTER_MINS_GTE: ULong = 0x3000uL
        const val OPS_BREAK_REQUIRED_AFTER_MINS_LT: ULong = 0x4000uL
        const val OPS_BREAK_REQUIRED_AFTER_MINS_LTE: ULong = 0x5000uL
        const val OPS_TRANSPORT_EQ: ULong = 0x8000uL
        const val OPS_TRANSPORT_GT: ULong = 0x10000uL
        const val OPS_TRANSPORT_GTE: ULong = 0x18000uL
        const val OPS_TRANSPORT_LT: ULong = 0x20000uL
        const val OPS_TRANSPORT_LTE: ULong = 0x28000uL
        const val OPS_DISTINCT_STAFF_PER_DAY_EQ: ULong = 0x40000uL
        const val OPS_DISTINCT_STAFF_PER_DAY_GT: ULong = 0x80000uL
        const val OPS_DISTINCT_STAFF_PER_DAY_GTE: ULong = 0xC0000uL
        const val OPS_DISTINCT_STAFF_PER_DAY_LT: ULong = 0x100000uL
        const val OPS_DISTINCT_STAFF_PER_DAY_LTE: ULong = 0x140000uL
        const val OPS_STAFF_CALL_PER_DAY_EQ: ULong = 0x200000uL
        const val OPS_STAFF_CALL_PER_DAY_GT: ULong = 0x400000uL
        const val OPS_STAFF_CALL_PER_DAY_GTE: ULong = 0x600000uL
        const val OPS_STAFF_CALL_PER_DAY_LT: ULong = 0x800000uL
        const val OPS_STAFF_CALL_PER_DAY_LTE: ULong = 0xA00000uL
        const val OPS_USERNAME_EQ: ULong = 0x1000000uL
        const val OPS_USERNAME_STARTS_WITH: ULong = 0x6000000uL
        const val OPS_USERNAME_CONTAINS: ULong = 0x7000000uL
    }
    suspend fun listMeta(
        id: Long = 0,
        userId: Long = 0,
        availability: ULong = 0uL,
        breakMins: UShort = 0u,
        breakRequiredAfterMins: UShort = 0u,
        transport: UByte = 0u,
        distinctStaffPerDay: UByte = 0u,
        staffCallPerDay: UByte = 0u,
        username: String = "",
        ops: ULong = 0uL,
    ): UserListMetaRef
    suspend fun createListMeta(
        userId: Long,
        availability: ULong,
        breakMins: UShort,
        breakRequiredAfterMins: UShort,
        transport: UByte,
        distinctStaffPerDay: UByte,
        staffCallPerDay: UByte,
        username: String,
    ): UserListMetaRef
    suspend fun updateListMeta(
        id: Long,
        userId: Long,
        availability: ULong,
        breakMins: UShort,
        breakRequiredAfterMins: UShort,
        transport: UByte,
        distinctStaffPerDay: UByte,
        staffCallPerDay: UByte,
        username: String,
    )
    suspend fun patchListMetaUserId(
        id: Long,
        userId: Long,
    )
    suspend fun patchListMetaAvailability(
        id: Long,
        availability: ULong,
    )
    suspend fun patchListMetaBreakMins(
        id: Long,
        breakMins: UShort,
    )
    suspend fun patchListMetaBreakRequiredAfterMins(
        id: Long,
        breakRequiredAfterMins: UShort,
    )
    suspend fun patchListMetaTransport(
        id: Long,
        transport: UByte,
    )
    suspend fun patchListMetaDistinctStaffPerDay(
        id: Long,
        distinctStaffPerDay: UByte,
    )
    suspend fun patchListMetaStaffCallPerDay(
        id: Long,
        staffCallPerDay: UByte,
    )
    suspend fun patchListMetaUsername(
        id: Long,
        username: String,
    )
    object ListAddress {
        const val OPS_ID_EQ: ULong = 0x1uL
        const val OPS_ID_GT: ULong = 0x2uL
        const val OPS_ID_GTE: ULong = 0x3uL
        const val OPS_ID_LT: ULong = 0x4uL
        const val OPS_ID_LTE: ULong = 0x5uL
        const val OPS_USER_ID_EQ: ULong = 0x8uL
        const val OPS_USER_ID_GT: ULong = 0x10uL
        const val OPS_USER_ID_GTE: ULong = 0x18uL
        const val OPS_USER_ID_LT: ULong = 0x20uL
        const val OPS_USER_ID_LTE: ULong = 0x28uL
        const val OPS_ADDRESS1_EQ: ULong = 0x40uL
        const val OPS_ADDRESS1_STARTS_WITH: ULong = 0x180uL
        const val OPS_ADDRESS1_CONTAINS: ULong = 0x1C0uL
        const val OPS_ADDRESS2_EQ: ULong = 0x200uL
        const val OPS_ADDRESS2_STARTS_WITH: ULong = 0xC00uL
        const val OPS_ADDRESS2_CONTAINS: ULong = 0xE00uL
        const val OPS_TOWN_EQ: ULong = 0x1000uL
        const val OPS_TOWN_STARTS_WITH: ULong = 0x6000uL
        const val OPS_TOWN_CONTAINS: ULong = 0x7000uL
        const val OPS_POSTCODE_EQ: ULong = 0x8000uL
        const val OPS_POSTCODE_STARTS_WITH: ULong = 0x30000uL
        const val OPS_POSTCODE_CONTAINS: ULong = 0x38000uL
        const val OPS_COUNTRY_EQ: ULong = 0x40000uL
        const val OPS_COUNTRY_STARTS_WITH: ULong = 0x180000uL
        const val OPS_COUNTRY_CONTAINS: ULong = 0x1C0000uL
    }
    suspend fun listAddress(
        id: Long = 0,
        userId: Long = 0,
        address1: String = "",
        address2: String = "",
        town: String = "",
        postcode: String = "",
        country: String = "",
        ops: ULong = 0uL,
    ): UserListAddressRef
    suspend fun createListAddress(
        userId: Long,
        address1: String,
        address2: String,
        town: String,
        postcode: String,
        country: String,
    ): UserListAddressRef
    suspend fun updateListAddress(
        id: Long,
        userId: Long,
        address1: String,
        address2: String,
        town: String,
        postcode: String,
        country: String,
    )
    suspend fun patchListAddressUserId(
        id: Long,
        userId: Long,
    )
    suspend fun patchListAddressAddress1(
        id: Long,
        address1: String,
    )
    suspend fun patchListAddressAddress2(
        id: Long,
        address2: String,
    )
    suspend fun patchListAddressTown(
        id: Long,
        town: String,
    )
    suspend fun patchListAddressPostcode(
        id: Long,
        postcode: String,
    )
    suspend fun patchListAddressCountry(
        id: Long,
        country: String,
    )
}

fun createRealUserService(kv: KvService, http: HttpService): UserService = RealUserService(kv, http)

class RealUserService(
    private val kv: KvService,
    private val http: HttpService,
    private val log: LogService = createRealLogService("RealUserService"),
    private val url: String = "${kv.apiUrl}/api/user",
) : UserService {

    override suspend fun listOrg(
        id: Long,
        name: String,
        ops: ULong,
    ): UserListOrgRef {
        val filter = ByteArray(64)
        filter.writeLongLe(0, id)
        filter.writeText(16, 48, name)
        filter.writeLongLe(8, ops.toLong())
        val response = http.client.get("$url/list-org") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            log.e { "[listOrg] ${response.status}" }
            error("[listOrg] ${response.status}")
        }
        return UserListOrgRef(response.readRawBytes())
    }

    override suspend fun createListOrg(
        name: String,
    ): UserListOrgRef {
        val body = ByteArray(64)
        body.writeText(16, 48, name)
        val response = http.client.post("$url/list-org") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListOrg] ${response.status}" }
            error("[createListOrg] ${response.status}")
        }
        return UserListOrgRef(response.readRawBytes())
    }

    override suspend fun updateListOrg(
        id: Long,
        name: String,
    ) {
        val body = ByteArray(64)
        body.writeLongLe(0, id)
        body.writeText(16, 48, name)
        val response = http.client.put("$url/list-org") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListOrg] ${response.status}" }
            error("[updateListOrg] ${response.status}")
        }
    }

    override suspend fun patchListOrgName(
        id: Long,
        name: String,
    ) {
        val body = ByteArray(56)
        body.writeLongLe(0, id)
        body.writeText(8, 48, name)
        val response = http.client.patch("$url/list-org/name") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListOrgName] ${response.status}" }
            error("[patchListOrgName] ${response.status}")
        }
    }

    override suspend fun listId(
        id: Long,
        userType: UByte,
        password: String,
        ops: ULong,
    ): UserListIdRef {
        val filter = ByteArray(64)
        filter.writeLongLe(0, id)
        filter[16] = userType.toByte()
        filter.writeText(17, 32, password)
        filter.writeLongLe(8, ops.toLong())
        val response = http.client.get("$url/list-id") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            log.e { "[listId] ${response.status}" }
            error("[listId] ${response.status}")
        }
        return UserListIdRef(response.readRawBytes())
    }

    override suspend fun createListId(
        userType: UByte,
        password: String,
    ): UserListIdRef {
        val body = ByteArray(64)
        body[16] = userType.toByte()
        body.writeText(17, 32, password)
        val response = http.client.post("$url/list-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListId] ${response.status}" }
            error("[createListId] ${response.status}")
        }
        return UserListIdRef(response.readRawBytes())
    }

    override suspend fun updateListId(
        id: Long,
        userType: UByte,
        password: String,
    ) {
        val body = ByteArray(64)
        body.writeLongLe(0, id)
        body[16] = userType.toByte()
        body.writeText(17, 32, password)
        val response = http.client.put("$url/list-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListId] ${response.status}" }
            error("[updateListId] ${response.status}")
        }
    }

    override suspend fun patchListIdUserType(
        id: Long,
        userType: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = userType.toByte()
        val response = http.client.patch("$url/list-id/user-type") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListIdUserType] ${response.status}" }
            error("[patchListIdUserType] ${response.status}")
        }
    }

    override suspend fun patchListIdPassword(
        id: Long,
        password: String,
    ) {
        val body = ByteArray(40)
        body.writeLongLe(0, id)
        body.writeText(8, 32, password)
        val response = http.client.patch("$url/list-id/password") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListIdPassword] ${response.status}" }
            error("[patchListIdPassword] ${response.status}")
        }
    }

    override suspend fun listOrgLink(
        id: Long,
        orgId: Long,
        bId: Long,
        bKind: UByte,
        ops: ULong,
    ): UserListOrgLinkRef {
        val filter = ByteArray(64)
        filter.writeLongLe(0, id)
        filter.writeLongLe(16, orgId)
        filter.writeLongLe(24, bId)
        filter[32] = bKind.toByte()
        filter.writeLongLe(8, ops.toLong())
        val response = http.client.get("$url/list-org-link") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            log.e { "[listOrgLink] ${response.status}" }
            error("[listOrgLink] ${response.status}")
        }
        return UserListOrgLinkRef(response.readRawBytes())
    }

    override suspend fun createListOrgLink(
        orgId: Long,
        bId: Long,
        bKind: UByte,
    ): UserListOrgLinkRef {
        val body = ByteArray(64)
        body.writeLongLe(16, orgId)
        body.writeLongLe(24, bId)
        body[32] = bKind.toByte()
        val response = http.client.post("$url/list-org-link") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListOrgLink] ${response.status}" }
            error("[createListOrgLink] ${response.status}")
        }
        return UserListOrgLinkRef(response.readRawBytes())
    }

    override suspend fun updateListOrgLink(
        id: Long,
        orgId: Long,
        bId: Long,
        bKind: UByte,
    ) {
        val body = ByteArray(64)
        body.writeLongLe(0, id)
        body.writeLongLe(16, orgId)
        body.writeLongLe(24, bId)
        body[32] = bKind.toByte()
        val response = http.client.put("$url/list-org-link") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListOrgLink] ${response.status}" }
            error("[updateListOrgLink] ${response.status}")
        }
    }

    override suspend fun patchListOrgLinkOrgId(
        id: Long,
        orgId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, orgId)
        val response = http.client.patch("$url/list-org-link/org-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListOrgLinkOrgId] ${response.status}" }
            error("[patchListOrgLinkOrgId] ${response.status}")
        }
    }

    override suspend fun patchListOrgLinkBId(
        id: Long,
        bId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, bId)
        val response = http.client.patch("$url/list-org-link/b-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListOrgLinkBId] ${response.status}" }
            error("[patchListOrgLinkBId] ${response.status}")
        }
    }

    override suspend fun patchListOrgLinkBKind(
        id: Long,
        bKind: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = bKind.toByte()
        val response = http.client.patch("$url/list-org-link/b-kind") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListOrgLinkBKind] ${response.status}" }
            error("[patchListOrgLinkBKind] ${response.status}")
        }
    }

    override suspend fun listPersonal(
        id: Long,
        userId: Long,
        dateOfBirth: UShort,
        gender: UByte,
        firstName: String,
        lastName: String,
        ops: ULong,
    ): UserListPersonalRef {
        val filter = ByteArray(64)
        filter.writeLongLe(0, id)
        filter.writeLongLe(16, userId)
        filter.writeShortLe(24, dateOfBirth.toShort())
        filter[26] = gender.toByte()
        filter.writeText(27, 12, firstName)
        filter.writeText(39, 12, lastName)
        filter.writeLongLe(8, ops.toLong())
        val response = http.client.get("$url/list-personal") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            log.e { "[listPersonal] ${response.status}" }
            error("[listPersonal] ${response.status}")
        }
        return UserListPersonalRef(response.readRawBytes())
    }

    override suspend fun createListPersonal(
        userId: Long,
        dateOfBirth: UShort,
        gender: UByte,
        firstName: String,
        lastName: String,
    ): UserListPersonalRef {
        val body = ByteArray(64)
        body.writeLongLe(16, userId)
        body.writeShortLe(24, dateOfBirth.toShort())
        body[26] = gender.toByte()
        body.writeText(27, 12, firstName)
        body.writeText(39, 12, lastName)
        val response = http.client.post("$url/list-personal") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListPersonal] ${response.status}" }
            error("[createListPersonal] ${response.status}")
        }
        return UserListPersonalRef(response.readRawBytes())
    }

    override suspend fun updateListPersonal(
        id: Long,
        userId: Long,
        dateOfBirth: UShort,
        gender: UByte,
        firstName: String,
        lastName: String,
    ) {
        val body = ByteArray(64)
        body.writeLongLe(0, id)
        body.writeLongLe(16, userId)
        body.writeShortLe(24, dateOfBirth.toShort())
        body[26] = gender.toByte()
        body.writeText(27, 12, firstName)
        body.writeText(39, 12, lastName)
        val response = http.client.put("$url/list-personal") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListPersonal] ${response.status}" }
            error("[updateListPersonal] ${response.status}")
        }
    }

    override suspend fun patchListPersonalUserId(
        id: Long,
        userId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, userId)
        val response = http.client.patch("$url/list-personal/user-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListPersonalUserId] ${response.status}" }
            error("[patchListPersonalUserId] ${response.status}")
        }
    }

    override suspend fun patchListPersonalDateOfBirth(
        id: Long,
        dateOfBirth: UShort,
    ) {
        val body = ByteArray(10)
        body.writeLongLe(0, id)
        body.writeShortLe(8, dateOfBirth.toShort())
        val response = http.client.patch("$url/list-personal/date-of-birth") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListPersonalDateOfBirth] ${response.status}" }
            error("[patchListPersonalDateOfBirth] ${response.status}")
        }
    }

    override suspend fun patchListPersonalGender(
        id: Long,
        gender: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = gender.toByte()
        val response = http.client.patch("$url/list-personal/gender") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListPersonalGender] ${response.status}" }
            error("[patchListPersonalGender] ${response.status}")
        }
    }

    override suspend fun patchListPersonalFirstName(
        id: Long,
        firstName: String,
    ) {
        val body = ByteArray(20)
        body.writeLongLe(0, id)
        body.writeText(8, 12, firstName)
        val response = http.client.patch("$url/list-personal/first-name") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListPersonalFirstName] ${response.status}" }
            error("[patchListPersonalFirstName] ${response.status}")
        }
    }

    override suspend fun patchListPersonalLastName(
        id: Long,
        lastName: String,
    ) {
        val body = ByteArray(20)
        body.writeLongLe(0, id)
        body.writeText(8, 12, lastName)
        val response = http.client.patch("$url/list-personal/last-name") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListPersonalLastName] ${response.status}" }
            error("[patchListPersonalLastName] ${response.status}")
        }
    }

    override suspend fun listMeta(
        id: Long,
        userId: Long,
        availability: ULong,
        breakMins: UShort,
        breakRequiredAfterMins: UShort,
        transport: UByte,
        distinctStaffPerDay: UByte,
        staffCallPerDay: UByte,
        username: String,
        ops: ULong,
    ): UserListMetaRef {
        val filter = ByteArray(64)
        filter.writeLongLe(0, id)
        filter.writeLongLe(16, userId)
        filter.writeLongLe(24, availability.toLong())
        filter.writeShortLe(32, breakMins.toShort())
        filter.writeShortLe(34, breakRequiredAfterMins.toShort())
        filter[36] = transport.toByte()
        filter[37] = distinctStaffPerDay.toByte()
        filter[38] = staffCallPerDay.toByte()
        filter.writeText(39, 12, username)
        filter.writeLongLe(8, ops.toLong())
        val response = http.client.get("$url/list-meta") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            log.e { "[listMeta] ${response.status}" }
            error("[listMeta] ${response.status}")
        }
        return UserListMetaRef(response.readRawBytes())
    }

    override suspend fun createListMeta(
        userId: Long,
        availability: ULong,
        breakMins: UShort,
        breakRequiredAfterMins: UShort,
        transport: UByte,
        distinctStaffPerDay: UByte,
        staffCallPerDay: UByte,
        username: String,
    ): UserListMetaRef {
        val body = ByteArray(64)
        body.writeLongLe(16, userId)
        body.writeLongLe(24, availability.toLong())
        body.writeShortLe(32, breakMins.toShort())
        body.writeShortLe(34, breakRequiredAfterMins.toShort())
        body[36] = transport.toByte()
        body[37] = distinctStaffPerDay.toByte()
        body[38] = staffCallPerDay.toByte()
        body.writeText(39, 12, username)
        val response = http.client.post("$url/list-meta") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListMeta] ${response.status}" }
            error("[createListMeta] ${response.status}")
        }
        return UserListMetaRef(response.readRawBytes())
    }

    override suspend fun updateListMeta(
        id: Long,
        userId: Long,
        availability: ULong,
        breakMins: UShort,
        breakRequiredAfterMins: UShort,
        transport: UByte,
        distinctStaffPerDay: UByte,
        staffCallPerDay: UByte,
        username: String,
    ) {
        val body = ByteArray(64)
        body.writeLongLe(0, id)
        body.writeLongLe(16, userId)
        body.writeLongLe(24, availability.toLong())
        body.writeShortLe(32, breakMins.toShort())
        body.writeShortLe(34, breakRequiredAfterMins.toShort())
        body[36] = transport.toByte()
        body[37] = distinctStaffPerDay.toByte()
        body[38] = staffCallPerDay.toByte()
        body.writeText(39, 12, username)
        val response = http.client.put("$url/list-meta") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListMeta] ${response.status}" }
            error("[updateListMeta] ${response.status}")
        }
    }

    override suspend fun patchListMetaUserId(
        id: Long,
        userId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, userId)
        val response = http.client.patch("$url/list-meta/user-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListMetaUserId] ${response.status}" }
            error("[patchListMetaUserId] ${response.status}")
        }
    }

    override suspend fun patchListMetaAvailability(
        id: Long,
        availability: ULong,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, availability.toLong())
        val response = http.client.patch("$url/list-meta/availability") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListMetaAvailability] ${response.status}" }
            error("[patchListMetaAvailability] ${response.status}")
        }
    }

    override suspend fun patchListMetaBreakMins(
        id: Long,
        breakMins: UShort,
    ) {
        val body = ByteArray(10)
        body.writeLongLe(0, id)
        body.writeShortLe(8, breakMins.toShort())
        val response = http.client.patch("$url/list-meta/break-mins") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListMetaBreakMins] ${response.status}" }
            error("[patchListMetaBreakMins] ${response.status}")
        }
    }

    override suspend fun patchListMetaBreakRequiredAfterMins(
        id: Long,
        breakRequiredAfterMins: UShort,
    ) {
        val body = ByteArray(10)
        body.writeLongLe(0, id)
        body.writeShortLe(8, breakRequiredAfterMins.toShort())
        val response = http.client.patch("$url/list-meta/break-required-after-mins") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListMetaBreakRequiredAfterMins] ${response.status}" }
            error("[patchListMetaBreakRequiredAfterMins] ${response.status}")
        }
    }

    override suspend fun patchListMetaTransport(
        id: Long,
        transport: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = transport.toByte()
        val response = http.client.patch("$url/list-meta/transport") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListMetaTransport] ${response.status}" }
            error("[patchListMetaTransport] ${response.status}")
        }
    }

    override suspend fun patchListMetaDistinctStaffPerDay(
        id: Long,
        distinctStaffPerDay: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = distinctStaffPerDay.toByte()
        val response = http.client.patch("$url/list-meta/distinct-staff-per-day") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListMetaDistinctStaffPerDay] ${response.status}" }
            error("[patchListMetaDistinctStaffPerDay] ${response.status}")
        }
    }

    override suspend fun patchListMetaStaffCallPerDay(
        id: Long,
        staffCallPerDay: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = staffCallPerDay.toByte()
        val response = http.client.patch("$url/list-meta/staff-call-per-day") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListMetaStaffCallPerDay] ${response.status}" }
            error("[patchListMetaStaffCallPerDay] ${response.status}")
        }
    }

    override suspend fun patchListMetaUsername(
        id: Long,
        username: String,
    ) {
        val body = ByteArray(20)
        body.writeLongLe(0, id)
        body.writeText(8, 12, username)
        val response = http.client.patch("$url/list-meta/username") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListMetaUsername] ${response.status}" }
            error("[patchListMetaUsername] ${response.status}")
        }
    }

    override suspend fun listAddress(
        id: Long,
        userId: Long,
        address1: String,
        address2: String,
        town: String,
        postcode: String,
        country: String,
        ops: ULong,
    ): UserListAddressRef {
        val filter = ByteArray(64)
        filter.writeLongLe(0, id)
        filter.writeLongLe(16, userId)
        filter.writeText(24, 12, address1)
        filter.writeText(36, 10, address2)
        filter.writeText(46, 8, town)
        filter.writeText(54, 8, postcode)
        filter.writeText(62, 2, country)
        filter.writeLongLe(8, ops.toLong())
        val response = http.client.get("$url/list-address") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            log.e { "[listAddress] ${response.status}" }
            error("[listAddress] ${response.status}")
        }
        return UserListAddressRef(response.readRawBytes())
    }

    override suspend fun createListAddress(
        userId: Long,
        address1: String,
        address2: String,
        town: String,
        postcode: String,
        country: String,
    ): UserListAddressRef {
        val body = ByteArray(64)
        body.writeLongLe(16, userId)
        body.writeText(24, 12, address1)
        body.writeText(36, 10, address2)
        body.writeText(46, 8, town)
        body.writeText(54, 8, postcode)
        body.writeText(62, 2, country)
        val response = http.client.post("$url/list-address") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListAddress] ${response.status}" }
            error("[createListAddress] ${response.status}")
        }
        return UserListAddressRef(response.readRawBytes())
    }

    override suspend fun updateListAddress(
        id: Long,
        userId: Long,
        address1: String,
        address2: String,
        town: String,
        postcode: String,
        country: String,
    ) {
        val body = ByteArray(64)
        body.writeLongLe(0, id)
        body.writeLongLe(16, userId)
        body.writeText(24, 12, address1)
        body.writeText(36, 10, address2)
        body.writeText(46, 8, town)
        body.writeText(54, 8, postcode)
        body.writeText(62, 2, country)
        val response = http.client.put("$url/list-address") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListAddress] ${response.status}" }
            error("[updateListAddress] ${response.status}")
        }
    }

    override suspend fun patchListAddressUserId(
        id: Long,
        userId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, userId)
        val response = http.client.patch("$url/list-address/user-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListAddressUserId] ${response.status}" }
            error("[patchListAddressUserId] ${response.status}")
        }
    }

    override suspend fun patchListAddressAddress1(
        id: Long,
        address1: String,
    ) {
        val body = ByteArray(20)
        body.writeLongLe(0, id)
        body.writeText(8, 12, address1)
        val response = http.client.patch("$url/list-address/address1") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListAddressAddress1] ${response.status}" }
            error("[patchListAddressAddress1] ${response.status}")
        }
    }

    override suspend fun patchListAddressAddress2(
        id: Long,
        address2: String,
    ) {
        val body = ByteArray(18)
        body.writeLongLe(0, id)
        body.writeText(8, 10, address2)
        val response = http.client.patch("$url/list-address/address2") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListAddressAddress2] ${response.status}" }
            error("[patchListAddressAddress2] ${response.status}")
        }
    }

    override suspend fun patchListAddressTown(
        id: Long,
        town: String,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeText(8, 8, town)
        val response = http.client.patch("$url/list-address/town") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListAddressTown] ${response.status}" }
            error("[patchListAddressTown] ${response.status}")
        }
    }

    override suspend fun patchListAddressPostcode(
        id: Long,
        postcode: String,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeText(8, 8, postcode)
        val response = http.client.patch("$url/list-address/postcode") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListAddressPostcode] ${response.status}" }
            error("[patchListAddressPostcode] ${response.status}")
        }
    }

    override suspend fun patchListAddressCountry(
        id: Long,
        country: String,
    ) {
        val body = ByteArray(10)
        body.writeLongLe(0, id)
        body.writeText(8, 2, country)
        val response = http.client.patch("$url/list-address/country") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListAddressCountry] ${response.status}" }
            error("[patchListAddressCountry] ${response.status}")
        }
    }
}
