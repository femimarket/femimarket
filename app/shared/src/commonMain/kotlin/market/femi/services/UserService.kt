//package market.femi.services
//
//import io.ktor.client.request.forms.InputProvider
//import io.ktor.client.request.forms.formData
//import io.ktor.client.request.forms.submitFormWithBinaryData
//import io.ktor.client.request.get
//import io.ktor.client.request.header
//import io.ktor.client.request.patch
//import io.ktor.client.request.post
//import io.ktor.client.request.put
//import io.ktor.client.request.setBody
//import io.ktor.client.statement.bodyAsText
//import io.ktor.client.statement.readRawBytes
//import io.ktor.http.ContentType
//import io.ktor.http.HttpMethod
//import io.ktor.http.contentType
//import io.ktor.http.isSuccess
//import io.ktor.utils.io.core.ByteReadPacket
//import market.femi.models.UserListIdRef
//import market.femi.models.UserListMetaRef
//import market.femi.models.UserListOrgLinkRef
//import market.femi.models.UserListOrgRef
//import market.femi.models.UserListPersonalRef
//import market.femi.models.writeLongLe
//import market.femi.models.writeShortLe
//import market.femi.models.writeText
//
//interface UserService {
//    object ListOrg {
//        const val OPS_ID_EQ: ULong = 0x1uL
//        const val OPS_ID_GT: ULong = 0x2uL
//        const val OPS_ID_GTE: ULong = 0x3uL
//        const val OPS_ID_LT: ULong = 0x4uL
//        const val OPS_ID_LTE: ULong = 0x5uL
//        const val OPS_NAME_EQ: ULong = 0x8uL
//        const val OPS_NAME_STARTS_WITH: ULong = 0x30uL
//        const val OPS_NAME_CONTAINS: ULong = 0x38uL
//    }
//    suspend fun listOrg(
//        namespace: String,
//        id: Long = 0,
//        name: String = "",
//        ops: ULong = 0uL,
//    ): UserListOrgRef
//    suspend fun createListOrg(
//        namespace: String,
//        name: String,
//    ): UserListOrgRef
//    suspend fun updateListOrg(
//        namespace: String,
//        id: Long,
//        name: String,
//    )
//    suspend fun patchListOrgName(
//        namespace: String,
//        id: Long,
//        name: String,
//    )
//    object ListId {
//        const val OPS_ID_EQ: ULong = 0x1uL
//        const val OPS_ID_GT: ULong = 0x2uL
//        const val OPS_ID_GTE: ULong = 0x3uL
//        const val OPS_ID_LT: ULong = 0x4uL
//        const val OPS_ID_LTE: ULong = 0x5uL
//        const val OPS_USER_TYPE_EQ: ULong = 0x8uL
//        const val OPS_USER_TYPE_GT: ULong = 0x10uL
//        const val OPS_USER_TYPE_GTE: ULong = 0x18uL
//        const val OPS_USER_TYPE_LT: ULong = 0x20uL
//        const val OPS_USER_TYPE_LTE: ULong = 0x28uL
//        const val OPS_PASSWORD_EQ: ULong = 0x40uL
//        const val OPS_PASSWORD_STARTS_WITH: ULong = 0x180uL
//        const val OPS_PASSWORD_CONTAINS: ULong = 0x1C0uL
//        const val OPS_ASSET_ID_EQ: ULong = 0x200uL
//        const val OPS_ASSET_ID_GT: ULong = 0x400uL
//        const val OPS_ASSET_ID_GTE: ULong = 0x600uL
//        const val OPS_ASSET_ID_LT: ULong = 0x800uL
//        const val OPS_ASSET_ID_LTE: ULong = 0xA00uL
//    }
//    suspend fun listId(
//        namespace: String,
//        id: Long = 0,
//        userType: UByte = 0u,
//        password: String = "",
//        assetId: Long = 0,
//        ops: ULong = 0uL,
//    ): UserListIdRef
//    suspend fun createListId(
//        namespace: String,
//        userType: UByte,
//        password: String,
//        assetId: Long,
//    ): UserListIdRef
//    suspend fun updateListId(
//        namespace: String,
//        id: Long,
//        userType: UByte,
//        password: String,
//        assetId: Long,
//    )
//    suspend fun patchListIdUserType(
//        namespace: String,
//        id: Long,
//        userType: UByte,
//    )
//    suspend fun patchListIdPassword(
//        namespace: String,
//        id: Long,
//        password: String,
//    )
//    suspend fun patchListIdAssetId(
//        namespace: String,
//        id: Long,
//        assetId: Long,
//    )
//    object ListOrgLink {
//        const val OPS_ID_EQ: ULong = 0x1uL
//        const val OPS_ID_GT: ULong = 0x2uL
//        const val OPS_ID_GTE: ULong = 0x3uL
//        const val OPS_ID_LT: ULong = 0x4uL
//        const val OPS_ID_LTE: ULong = 0x5uL
//        const val OPS_ORG_ID_EQ: ULong = 0x8uL
//        const val OPS_ORG_ID_GT: ULong = 0x10uL
//        const val OPS_ORG_ID_GTE: ULong = 0x18uL
//        const val OPS_ORG_ID_LT: ULong = 0x20uL
//        const val OPS_ORG_ID_LTE: ULong = 0x28uL
//        const val OPS_B_ID_EQ: ULong = 0x40uL
//        const val OPS_B_ID_GT: ULong = 0x80uL
//        const val OPS_B_ID_GTE: ULong = 0xC0uL
//        const val OPS_B_ID_LT: ULong = 0x100uL
//        const val OPS_B_ID_LTE: ULong = 0x140uL
//        const val OPS_B_KIND_EQ: ULong = 0x200uL
//        const val OPS_B_KIND_GT: ULong = 0x400uL
//        const val OPS_B_KIND_GTE: ULong = 0x600uL
//        const val OPS_B_KIND_LT: ULong = 0x800uL
//        const val OPS_B_KIND_LTE: ULong = 0xA00uL
//    }
//    suspend fun listOrgLink(
//        namespace: String,
//        id: Long = 0,
//        orgId: Long = 0,
//        bId: Long = 0,
//        bKind: UByte = 0u,
//        ops: ULong = 0uL,
//    ): UserListOrgLinkRef
//    suspend fun createListOrgLink(
//        namespace: String,
//        orgId: Long,
//        bId: Long,
//        bKind: UByte,
//    ): UserListOrgLinkRef
//    suspend fun updateListOrgLink(
//        namespace: String,
//        id: Long,
//        orgId: Long,
//        bId: Long,
//        bKind: UByte,
//    )
//    suspend fun patchListOrgLinkOrgId(
//        namespace: String,
//        id: Long,
//        orgId: Long,
//    )
//    suspend fun patchListOrgLinkBId(
//        namespace: String,
//        id: Long,
//        bId: Long,
//    )
//    suspend fun patchListOrgLinkBKind(
//        namespace: String,
//        id: Long,
//        bKind: UByte,
//    )
//    object ListPersonal {
//        const val OPS_ID_EQ: ULong = 0x1uL
//        const val OPS_ID_GT: ULong = 0x2uL
//        const val OPS_ID_GTE: ULong = 0x3uL
//        const val OPS_ID_LT: ULong = 0x4uL
//        const val OPS_ID_LTE: ULong = 0x5uL
//        const val OPS_USER_ID_EQ: ULong = 0x8uL
//        const val OPS_USER_ID_GT: ULong = 0x10uL
//        const val OPS_USER_ID_GTE: ULong = 0x18uL
//        const val OPS_USER_ID_LT: ULong = 0x20uL
//        const val OPS_USER_ID_LTE: ULong = 0x28uL
//        const val OPS_DATE_OF_BIRTH_EQ: ULong = 0x40uL
//        const val OPS_DATE_OF_BIRTH_GT: ULong = 0x80uL
//        const val OPS_DATE_OF_BIRTH_GTE: ULong = 0xC0uL
//        const val OPS_DATE_OF_BIRTH_LT: ULong = 0x100uL
//        const val OPS_DATE_OF_BIRTH_LTE: ULong = 0x140uL
//        const val OPS_GENDER_EQ: ULong = 0x200uL
//        const val OPS_GENDER_GT: ULong = 0x400uL
//        const val OPS_GENDER_GTE: ULong = 0x600uL
//        const val OPS_GENDER_LT: ULong = 0x800uL
//        const val OPS_GENDER_LTE: ULong = 0xA00uL
//        const val OPS_FIRST_NAME_EQ: ULong = 0x1000uL
//        const val OPS_FIRST_NAME_STARTS_WITH: ULong = 0x6000uL
//        const val OPS_FIRST_NAME_CONTAINS: ULong = 0x7000uL
//        const val OPS_LAST_NAME_EQ: ULong = 0x8000uL
//        const val OPS_LAST_NAME_STARTS_WITH: ULong = 0x30000uL
//        const val OPS_LAST_NAME_CONTAINS: ULong = 0x38000uL
//    }
//    suspend fun listPersonal(
//        namespace: String,
//        id: Long = 0,
//        userId: Long = 0,
//        dateOfBirth: UShort = 0u,
//        gender: UByte = 0u,
//        firstName: String = "",
//        lastName: String = "",
//        ops: ULong = 0uL,
//    ): UserListPersonalRef
//    suspend fun createListPersonal(
//        namespace: String,
//        userId: Long,
//        dateOfBirth: UShort,
//        gender: UByte,
//        firstName: String,
//        lastName: String,
//    ): UserListPersonalRef
//    suspend fun updateListPersonal(
//        namespace: String,
//        id: Long,
//        userId: Long,
//        dateOfBirth: UShort,
//        gender: UByte,
//        firstName: String,
//        lastName: String,
//    )
//    suspend fun patchListPersonalUserId(
//        namespace: String,
//        id: Long,
//        userId: Long,
//    )
//    suspend fun patchListPersonalDateOfBirth(
//        namespace: String,
//        id: Long,
//        dateOfBirth: UShort,
//    )
//    suspend fun patchListPersonalGender(
//        namespace: String,
//        id: Long,
//        gender: UByte,
//    )
//    suspend fun patchListPersonalFirstName(
//        namespace: String,
//        id: Long,
//        firstName: String,
//    )
//    suspend fun patchListPersonalLastName(
//        namespace: String,
//        id: Long,
//        lastName: String,
//    )
//    object ListMeta {
//        const val OPS_ID_EQ: ULong = 0x1uL
//        const val OPS_ID_GT: ULong = 0x2uL
//        const val OPS_ID_GTE: ULong = 0x3uL
//        const val OPS_ID_LT: ULong = 0x4uL
//        const val OPS_ID_LTE: ULong = 0x5uL
//        const val OPS_USER_ID_EQ: ULong = 0x8uL
//        const val OPS_USER_ID_GT: ULong = 0x10uL
//        const val OPS_USER_ID_GTE: ULong = 0x18uL
//        const val OPS_USER_ID_LT: ULong = 0x20uL
//        const val OPS_USER_ID_LTE: ULong = 0x28uL
//        const val OPS_AVAILABILITY_EQ: ULong = 0x40uL
//        const val OPS_AVAILABILITY_GT: ULong = 0x80uL
//        const val OPS_AVAILABILITY_GTE: ULong = 0xC0uL
//        const val OPS_AVAILABILITY_LT: ULong = 0x100uL
//        const val OPS_AVAILABILITY_LTE: ULong = 0x140uL
//        const val OPS_BREAK_MINS_EQ: ULong = 0x200uL
//        const val OPS_BREAK_MINS_GT: ULong = 0x400uL
//        const val OPS_BREAK_MINS_GTE: ULong = 0x600uL
//        const val OPS_BREAK_MINS_LT: ULong = 0x800uL
//        const val OPS_BREAK_MINS_LTE: ULong = 0xA00uL
//        const val OPS_BREAK_REQUIRED_AFTER_MINS_EQ: ULong = 0x1000uL
//        const val OPS_BREAK_REQUIRED_AFTER_MINS_GT: ULong = 0x2000uL
//        const val OPS_BREAK_REQUIRED_AFTER_MINS_GTE: ULong = 0x3000uL
//        const val OPS_BREAK_REQUIRED_AFTER_MINS_LT: ULong = 0x4000uL
//        const val OPS_BREAK_REQUIRED_AFTER_MINS_LTE: ULong = 0x5000uL
//        const val OPS_TRANSPORT_EQ: ULong = 0x8000uL
//        const val OPS_TRANSPORT_GT: ULong = 0x10000uL
//        const val OPS_TRANSPORT_GTE: ULong = 0x18000uL
//        const val OPS_TRANSPORT_LT: ULong = 0x20000uL
//        const val OPS_TRANSPORT_LTE: ULong = 0x28000uL
//        const val OPS_DISTINCT_STAFF_PER_DAY_EQ: ULong = 0x40000uL
//        const val OPS_DISTINCT_STAFF_PER_DAY_GT: ULong = 0x80000uL
//        const val OPS_DISTINCT_STAFF_PER_DAY_GTE: ULong = 0xC0000uL
//        const val OPS_DISTINCT_STAFF_PER_DAY_LT: ULong = 0x100000uL
//        const val OPS_DISTINCT_STAFF_PER_DAY_LTE: ULong = 0x140000uL
//        const val OPS_STAFF_CALL_PER_DAY_EQ: ULong = 0x200000uL
//        const val OPS_STAFF_CALL_PER_DAY_GT: ULong = 0x400000uL
//        const val OPS_STAFF_CALL_PER_DAY_GTE: ULong = 0x600000uL
//        const val OPS_STAFF_CALL_PER_DAY_LT: ULong = 0x800000uL
//        const val OPS_STAFF_CALL_PER_DAY_LTE: ULong = 0xA00000uL
//        const val OPS_USERNAME_EQ: ULong = 0x1000000uL
//        const val OPS_USERNAME_STARTS_WITH: ULong = 0x6000000uL
//        const val OPS_USERNAME_CONTAINS: ULong = 0x7000000uL
//    }
//    suspend fun listMeta(
//        namespace: String,
//        id: Long = 0,
//        userId: Long = 0,
//        availability: ULong = 0uL,
//        breakMins: UShort = 0u,
//        breakRequiredAfterMins: UShort = 0u,
//        transport: UByte = 0u,
//        distinctStaffPerDay: UByte = 0u,
//        staffCallPerDay: UByte = 0u,
//        username: String = "",
//        ops: ULong = 0uL,
//    ): UserListMetaRef
//    suspend fun createListMeta(
//        namespace: String,
//        userId: Long,
//        availability: ULong,
//        breakMins: UShort,
//        breakRequiredAfterMins: UShort,
//        transport: UByte,
//        distinctStaffPerDay: UByte,
//        staffCallPerDay: UByte,
//        username: String,
//    ): UserListMetaRef
//    suspend fun updateListMeta(
//        namespace: String,
//        id: Long,
//        userId: Long,
//        availability: ULong,
//        breakMins: UShort,
//        breakRequiredAfterMins: UShort,
//        transport: UByte,
//        distinctStaffPerDay: UByte,
//        staffCallPerDay: UByte,
//        username: String,
//    )
//    suspend fun patchListMetaUserId(
//        namespace: String,
//        id: Long,
//        userId: Long,
//    )
//    suspend fun patchListMetaAvailability(
//        namespace: String,
//        id: Long,
//        availability: ULong,
//    )
//    suspend fun patchListMetaBreakMins(
//        namespace: String,
//        id: Long,
//        breakMins: UShort,
//    )
//    suspend fun patchListMetaBreakRequiredAfterMins(
//        namespace: String,
//        id: Long,
//        breakRequiredAfterMins: UShort,
//    )
//    suspend fun patchListMetaTransport(
//        namespace: String,
//        id: Long,
//        transport: UByte,
//    )
//    suspend fun patchListMetaDistinctStaffPerDay(
//        namespace: String,
//        id: Long,
//        distinctStaffPerDay: UByte,
//    )
//    suspend fun patchListMetaStaffCallPerDay(
//        namespace: String,
//        id: Long,
//        staffCallPerDay: UByte,
//    )
//    suspend fun patchListMetaUsername(
//        namespace: String,
//        id: Long,
//        username: String,
//    )
//    suspend fun getName1000(
//        namespace: String,
//        bytes: ByteArray,
//    ): ByteArray
//    suspend fun nameSearch(
//        namespace: String,
//        bytes: ByteArray,
//    ): ByteArray
//}
//
//fun createRealUserService(kv: KvService, http: HttpService): UserService = RealUserService(kv, http)
//
//class RealUserService(
//    private val kv: KvService,
//    private val http: HttpService,
//    private val logger: LoggerService = createRealLoggerService("RealUserService"),
//    private val url: String = kv.apiUrl,
//) : UserService {
//
//    override suspend fun listOrg(
//        namespace: String,
//        id: Long,
//        name: String,
//        ops: ULong,
//    ): UserListOrgRef {
//        val filter = ByteArray(64)
//        filter.writeLongLe(0, id)
//        filter.writeText(16, 48, name)
//        filter.writeLongLe(8, ops.toLong())
//        val response = http.client.get("$url/api/$namespace/user/list-org") {
//            header("filter", filter.toHexString())
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[listOrg] ${response.status}: $reason" }
//            error("[listOrg] ${response.status}: $reason")
//        }
//        return UserListOrgRef(response.readRawBytes())
//    }
//
//    override suspend fun createListOrg(
//        namespace: String,
//        name: String,
//    ): UserListOrgRef {
//        val body = ByteArray(64)
//        body.writeText(16, 48, name)
//        val response = http.client.post("$url/api/$namespace/user/list-org") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[createListOrg] ${response.status}: $reason" }
//            error("[createListOrg] ${response.status}: $reason")
//        }
//        return UserListOrgRef(response.readRawBytes())
//    }
//
//    override suspend fun updateListOrg(
//        namespace: String,
//        id: Long,
//        name: String,
//    ) {
//        val body = ByteArray(64)
//        body.writeLongLe(0, id)
//        body.writeText(16, 48, name)
//        val response = http.client.put("$url/api/$namespace/user/list-org") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[updateListOrg] ${response.status}: $reason" }
//            error("[updateListOrg] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListOrgName(
//        namespace: String,
//        id: Long,
//        name: String,
//    ) {
//        val body = ByteArray(56)
//        body.writeLongLe(0, id)
//        body.writeText(8, 48, name)
//        val response = http.client.patch("$url/api/$namespace/user/list-org/name") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListOrgName] ${response.status}: $reason" }
//            error("[patchListOrgName] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun listId(
//        namespace: String,
//        id: Long,
//        userType: UByte,
//        password: String,
//        assetId: Long,
//        ops: ULong,
//    ): UserListIdRef {
//        val filter = ByteArray(64)
//        filter.writeLongLe(0, id)
//        filter[16] = userType.toByte()
//        filter.writeText(17, 32, password)
//        filter.writeLongLe(56, assetId)
//        filter.writeLongLe(8, ops.toLong())
//        val response = http.client.get("$url/api/$namespace/user/list-id") {
//            header("filter", filter.toHexString())
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[listId] ${response.status}: $reason" }
//            error("[listId] ${response.status}: $reason")
//        }
//        return UserListIdRef(response.readRawBytes())
//    }
//
//    override suspend fun createListId(
//        namespace: String,
//        userType: UByte,
//        password: String,
//        assetId: Long,
//    ): UserListIdRef {
//        val body = ByteArray(64)
//        body[16] = userType.toByte()
//        body.writeText(17, 32, password)
//        body.writeLongLe(56, assetId)
//        val response = http.client.post("$url/api/$namespace/user/list-id") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[createListId] ${response.status}: $reason" }
//            error("[createListId] ${response.status}: $reason")
//        }
//        return UserListIdRef(response.readRawBytes())
//    }
//
//    override suspend fun updateListId(
//        namespace: String,
//        id: Long,
//        userType: UByte,
//        password: String,
//        assetId: Long,
//    ) {
//        val body = ByteArray(64)
//        body.writeLongLe(0, id)
//        body[16] = userType.toByte()
//        body.writeText(17, 32, password)
//        body.writeLongLe(56, assetId)
//        val response = http.client.put("$url/api/$namespace/user/list-id") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[updateListId] ${response.status}: $reason" }
//            error("[updateListId] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListIdUserType(
//        namespace: String,
//        id: Long,
//        userType: UByte,
//    ) {
//        val body = ByteArray(9)
//        body.writeLongLe(0, id)
//        body[8] = userType.toByte()
//        val response = http.client.patch("$url/api/$namespace/user/list-id/user-type") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListIdUserType] ${response.status}: $reason" }
//            error("[patchListIdUserType] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListIdPassword(
//        namespace: String,
//        id: Long,
//        password: String,
//    ) {
//        val body = ByteArray(40)
//        body.writeLongLe(0, id)
//        body.writeText(8, 32, password)
//        val response = http.client.patch("$url/api/$namespace/user/list-id/password") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListIdPassword] ${response.status}: $reason" }
//            error("[patchListIdPassword] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListIdAssetId(
//        namespace: String,
//        id: Long,
//        assetId: Long,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, assetId)
//        val response = http.client.patch("$url/api/$namespace/user/list-id/asset-id") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListIdAssetId] ${response.status}: $reason" }
//            error("[patchListIdAssetId] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun listOrgLink(
//        namespace: String,
//        id: Long,
//        orgId: Long,
//        bId: Long,
//        bKind: UByte,
//        ops: ULong,
//    ): UserListOrgLinkRef {
//        val filter = ByteArray(64)
//        filter.writeLongLe(0, id)
//        filter.writeLongLe(16, orgId)
//        filter.writeLongLe(24, bId)
//        filter[32] = bKind.toByte()
//        filter.writeLongLe(8, ops.toLong())
//        val response = http.client.get("$url/api/$namespace/user/list-org-link") {
//            header("filter", filter.toHexString())
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[listOrgLink] ${response.status}: $reason" }
//            error("[listOrgLink] ${response.status}: $reason")
//        }
//        return UserListOrgLinkRef(response.readRawBytes())
//    }
//
//    override suspend fun createListOrgLink(
//        namespace: String,
//        orgId: Long,
//        bId: Long,
//        bKind: UByte,
//    ): UserListOrgLinkRef {
//        val body = ByteArray(64)
//        body.writeLongLe(16, orgId)
//        body.writeLongLe(24, bId)
//        body[32] = bKind.toByte()
//        val response = http.client.post("$url/api/$namespace/user/list-org-link") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[createListOrgLink] ${response.status}: $reason" }
//            error("[createListOrgLink] ${response.status}: $reason")
//        }
//        return UserListOrgLinkRef(response.readRawBytes())
//    }
//
//    override suspend fun updateListOrgLink(
//        namespace: String,
//        id: Long,
//        orgId: Long,
//        bId: Long,
//        bKind: UByte,
//    ) {
//        val body = ByteArray(64)
//        body.writeLongLe(0, id)
//        body.writeLongLe(16, orgId)
//        body.writeLongLe(24, bId)
//        body[32] = bKind.toByte()
//        val response = http.client.put("$url/api/$namespace/user/list-org-link") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[updateListOrgLink] ${response.status}: $reason" }
//            error("[updateListOrgLink] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListOrgLinkOrgId(
//        namespace: String,
//        id: Long,
//        orgId: Long,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, orgId)
//        val response = http.client.patch("$url/api/$namespace/user/list-org-link/org-id") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListOrgLinkOrgId] ${response.status}: $reason" }
//            error("[patchListOrgLinkOrgId] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListOrgLinkBId(
//        namespace: String,
//        id: Long,
//        bId: Long,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, bId)
//        val response = http.client.patch("$url/api/$namespace/user/list-org-link/b-id") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListOrgLinkBId] ${response.status}: $reason" }
//            error("[patchListOrgLinkBId] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListOrgLinkBKind(
//        namespace: String,
//        id: Long,
//        bKind: UByte,
//    ) {
//        val body = ByteArray(9)
//        body.writeLongLe(0, id)
//        body[8] = bKind.toByte()
//        val response = http.client.patch("$url/api/$namespace/user/list-org-link/b-kind") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListOrgLinkBKind] ${response.status}: $reason" }
//            error("[patchListOrgLinkBKind] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun listPersonal(
//        namespace: String,
//        id: Long,
//        userId: Long,
//        dateOfBirth: UShort,
//        gender: UByte,
//        firstName: String,
//        lastName: String,
//        ops: ULong,
//    ): UserListPersonalRef {
//        val filter = ByteArray(64)
//        filter.writeLongLe(0, id)
//        filter.writeLongLe(16, userId)
//        filter.writeShortLe(24, dateOfBirth.toShort())
//        filter[26] = gender.toByte()
//        filter.writeText(27, 12, firstName)
//        filter.writeText(39, 12, lastName)
//        filter.writeLongLe(8, ops.toLong())
//        val response = http.client.get("$url/api/$namespace/user/list-personal") {
//            header("filter", filter.toHexString())
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[listPersonal] ${response.status}: $reason" }
//            error("[listPersonal] ${response.status}: $reason")
//        }
//        return UserListPersonalRef(response.readRawBytes())
//    }
//
//    override suspend fun createListPersonal(
//        namespace: String,
//        userId: Long,
//        dateOfBirth: UShort,
//        gender: UByte,
//        firstName: String,
//        lastName: String,
//    ): UserListPersonalRef {
//        val body = ByteArray(64)
//        body.writeLongLe(16, userId)
//        body.writeShortLe(24, dateOfBirth.toShort())
//        body[26] = gender.toByte()
//        body.writeText(27, 12, firstName)
//        body.writeText(39, 12, lastName)
//        val response = http.client.post("$url/api/$namespace/user/list-personal") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[createListPersonal] ${response.status}: $reason" }
//            error("[createListPersonal] ${response.status}: $reason")
//        }
//        return UserListPersonalRef(response.readRawBytes())
//    }
//
//    override suspend fun updateListPersonal(
//        namespace: String,
//        id: Long,
//        userId: Long,
//        dateOfBirth: UShort,
//        gender: UByte,
//        firstName: String,
//        lastName: String,
//    ) {
//        val body = ByteArray(64)
//        body.writeLongLe(0, id)
//        body.writeLongLe(16, userId)
//        body.writeShortLe(24, dateOfBirth.toShort())
//        body[26] = gender.toByte()
//        body.writeText(27, 12, firstName)
//        body.writeText(39, 12, lastName)
//        val response = http.client.put("$url/api/$namespace/user/list-personal") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[updateListPersonal] ${response.status}: $reason" }
//            error("[updateListPersonal] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListPersonalUserId(
//        namespace: String,
//        id: Long,
//        userId: Long,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, userId)
//        val response = http.client.patch("$url/api/$namespace/user/list-personal/user-id") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListPersonalUserId] ${response.status}: $reason" }
//            error("[patchListPersonalUserId] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListPersonalDateOfBirth(
//        namespace: String,
//        id: Long,
//        dateOfBirth: UShort,
//    ) {
//        val body = ByteArray(10)
//        body.writeLongLe(0, id)
//        body.writeShortLe(8, dateOfBirth.toShort())
//        val response = http.client.patch("$url/api/$namespace/user/list-personal/date-of-birth") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListPersonalDateOfBirth] ${response.status}: $reason" }
//            error("[patchListPersonalDateOfBirth] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListPersonalGender(
//        namespace: String,
//        id: Long,
//        gender: UByte,
//    ) {
//        val body = ByteArray(9)
//        body.writeLongLe(0, id)
//        body[8] = gender.toByte()
//        val response = http.client.patch("$url/api/$namespace/user/list-personal/gender") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListPersonalGender] ${response.status}: $reason" }
//            error("[patchListPersonalGender] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListPersonalFirstName(
//        namespace: String,
//        id: Long,
//        firstName: String,
//    ) {
//        val body = ByteArray(20)
//        body.writeLongLe(0, id)
//        body.writeText(8, 12, firstName)
//        val response = http.client.patch("$url/api/$namespace/user/list-personal/first-name") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListPersonalFirstName] ${response.status}: $reason" }
//            error("[patchListPersonalFirstName] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListPersonalLastName(
//        namespace: String,
//        id: Long,
//        lastName: String,
//    ) {
//        val body = ByteArray(20)
//        body.writeLongLe(0, id)
//        body.writeText(8, 12, lastName)
//        val response = http.client.patch("$url/api/$namespace/user/list-personal/last-name") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListPersonalLastName] ${response.status}: $reason" }
//            error("[patchListPersonalLastName] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun listMeta(
//        namespace: String,
//        id: Long,
//        userId: Long,
//        availability: ULong,
//        breakMins: UShort,
//        breakRequiredAfterMins: UShort,
//        transport: UByte,
//        distinctStaffPerDay: UByte,
//        staffCallPerDay: UByte,
//        username: String,
//        ops: ULong,
//    ): UserListMetaRef {
//        val filter = ByteArray(64)
//        filter.writeLongLe(0, id)
//        filter.writeLongLe(16, userId)
//        filter.writeLongLe(24, availability.toLong())
//        filter.writeShortLe(32, breakMins.toShort())
//        filter.writeShortLe(34, breakRequiredAfterMins.toShort())
//        filter[36] = transport.toByte()
//        filter[37] = distinctStaffPerDay.toByte()
//        filter[38] = staffCallPerDay.toByte()
//        filter.writeText(39, 12, username)
//        filter.writeLongLe(8, ops.toLong())
//        val response = http.client.get("$url/api/$namespace/user/list-meta") {
//            header("filter", filter.toHexString())
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[listMeta] ${response.status}: $reason" }
//            error("[listMeta] ${response.status}: $reason")
//        }
//        return UserListMetaRef(response.readRawBytes())
//    }
//
//    override suspend fun createListMeta(
//        namespace: String,
//        userId: Long,
//        availability: ULong,
//        breakMins: UShort,
//        breakRequiredAfterMins: UShort,
//        transport: UByte,
//        distinctStaffPerDay: UByte,
//        staffCallPerDay: UByte,
//        username: String,
//    ): UserListMetaRef {
//        val body = ByteArray(64)
//        body.writeLongLe(16, userId)
//        body.writeLongLe(24, availability.toLong())
//        body.writeShortLe(32, breakMins.toShort())
//        body.writeShortLe(34, breakRequiredAfterMins.toShort())
//        body[36] = transport.toByte()
//        body[37] = distinctStaffPerDay.toByte()
//        body[38] = staffCallPerDay.toByte()
//        body.writeText(39, 12, username)
//        val response = http.client.post("$url/api/$namespace/user/list-meta") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[createListMeta] ${response.status}: $reason" }
//            error("[createListMeta] ${response.status}: $reason")
//        }
//        return UserListMetaRef(response.readRawBytes())
//    }
//
//    override suspend fun updateListMeta(
//        namespace: String,
//        id: Long,
//        userId: Long,
//        availability: ULong,
//        breakMins: UShort,
//        breakRequiredAfterMins: UShort,
//        transport: UByte,
//        distinctStaffPerDay: UByte,
//        staffCallPerDay: UByte,
//        username: String,
//    ) {
//        val body = ByteArray(64)
//        body.writeLongLe(0, id)
//        body.writeLongLe(16, userId)
//        body.writeLongLe(24, availability.toLong())
//        body.writeShortLe(32, breakMins.toShort())
//        body.writeShortLe(34, breakRequiredAfterMins.toShort())
//        body[36] = transport.toByte()
//        body[37] = distinctStaffPerDay.toByte()
//        body[38] = staffCallPerDay.toByte()
//        body.writeText(39, 12, username)
//        val response = http.client.put("$url/api/$namespace/user/list-meta") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[updateListMeta] ${response.status}: $reason" }
//            error("[updateListMeta] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListMetaUserId(
//        namespace: String,
//        id: Long,
//        userId: Long,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, userId)
//        val response = http.client.patch("$url/api/$namespace/user/list-meta/user-id") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListMetaUserId] ${response.status}: $reason" }
//            error("[patchListMetaUserId] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListMetaAvailability(
//        namespace: String,
//        id: Long,
//        availability: ULong,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, availability.toLong())
//        val response = http.client.patch("$url/api/$namespace/user/list-meta/availability") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListMetaAvailability] ${response.status}: $reason" }
//            error("[patchListMetaAvailability] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListMetaBreakMins(
//        namespace: String,
//        id: Long,
//        breakMins: UShort,
//    ) {
//        val body = ByteArray(10)
//        body.writeLongLe(0, id)
//        body.writeShortLe(8, breakMins.toShort())
//        val response = http.client.patch("$url/api/$namespace/user/list-meta/break-mins") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListMetaBreakMins] ${response.status}: $reason" }
//            error("[patchListMetaBreakMins] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListMetaBreakRequiredAfterMins(
//        namespace: String,
//        id: Long,
//        breakRequiredAfterMins: UShort,
//    ) {
//        val body = ByteArray(10)
//        body.writeLongLe(0, id)
//        body.writeShortLe(8, breakRequiredAfterMins.toShort())
//        val response = http.client.patch("$url/api/$namespace/user/list-meta/break-required-after-mins") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListMetaBreakRequiredAfterMins] ${response.status}: $reason" }
//            error("[patchListMetaBreakRequiredAfterMins] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListMetaTransport(
//        namespace: String,
//        id: Long,
//        transport: UByte,
//    ) {
//        val body = ByteArray(9)
//        body.writeLongLe(0, id)
//        body[8] = transport.toByte()
//        val response = http.client.patch("$url/api/$namespace/user/list-meta/transport") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListMetaTransport] ${response.status}: $reason" }
//            error("[patchListMetaTransport] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListMetaDistinctStaffPerDay(
//        namespace: String,
//        id: Long,
//        distinctStaffPerDay: UByte,
//    ) {
//        val body = ByteArray(9)
//        body.writeLongLe(0, id)
//        body[8] = distinctStaffPerDay.toByte()
//        val response = http.client.patch("$url/api/$namespace/user/list-meta/distinct-staff-per-day") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListMetaDistinctStaffPerDay] ${response.status}: $reason" }
//            error("[patchListMetaDistinctStaffPerDay] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListMetaStaffCallPerDay(
//        namespace: String,
//        id: Long,
//        staffCallPerDay: UByte,
//    ) {
//        val body = ByteArray(9)
//        body.writeLongLe(0, id)
//        body[8] = staffCallPerDay.toByte()
//        val response = http.client.patch("$url/api/$namespace/user/list-meta/staff-call-per-day") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListMetaStaffCallPerDay] ${response.status}: $reason" }
//            error("[patchListMetaStaffCallPerDay] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListMetaUsername(
//        namespace: String,
//        id: Long,
//        username: String,
//    ) {
//        val body = ByteArray(20)
//        body.writeLongLe(0, id)
//        body.writeText(8, 12, username)
//        val response = http.client.patch("$url/api/$namespace/user/list-meta/username") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListMetaUsername] ${response.status}: $reason" }
//            error("[patchListMetaUsername] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun getName1000(
//        namespace: String,
//        bytes: ByteArray,
//    ): ByteArray {
//        val body = ByteArray(64)
//        val response = http.client.submitFormWithBinaryData(
//            url = "$url/api/$namespace/user/get-name1000",
//            formData = formData {
//                append(
//                    "dto",
//                    InputProvider(body.size.toLong()) { ByteReadPacket(body) },
//                )
//                append(
//                    "file",
//                    InputProvider(bytes.size.toLong()) { ByteReadPacket(bytes) },
//                )
//            },
//        ) {
//            method = HttpMethod.Post
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[getName1000] ${response.status}: $reason" }
//            error("[getName1000] ${response.status}: $reason")
//        }
//        return response.readRawBytes()
//    }
//
//    override suspend fun nameSearch(
//        namespace: String,
//        bytes: ByteArray,
//    ): ByteArray {
//        val body = ByteArray(64)
//        val response = http.client.submitFormWithBinaryData(
//            url = "$url/api/$namespace/user/name-search",
//            formData = formData {
//                append(
//                    "dto",
//                    InputProvider(body.size.toLong()) { ByteReadPacket(body) },
//                )
//                append(
//                    "file",
//                    InputProvider(bytes.size.toLong()) { ByteReadPacket(bytes) },
//                )
//            },
//        ) {
//            method = HttpMethod.Post
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[nameSearch] ${response.status}: $reason" }
//            error("[nameSearch] ${response.status}: $reason")
//        }
//        return response.readRawBytes()
//    }
//}
//