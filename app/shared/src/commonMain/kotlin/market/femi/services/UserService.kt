package market.femi.services

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import io.ktor.client.plugins.auth.authProviders
import io.ktor.client.plugins.auth.providers.BearerAuthProvider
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
import kotlinx.datetime.LocalDate
import market.femi.models.USER_LIST_USER_RECORD_STRIDE
import market.femi.models.USER_LIST_ADDRESS_STRIDE
import market.femi.models.USER_LIST_CRED_STRIDE
import market.femi.models.USER_LIST_ID_STRIDE
import market.femi.models.USER_LIST_META_STRIDE
import market.femi.models.USER_LIST_ORG_LINK_STRIDE
import market.femi.models.USER_LIST_ORG_STRIDE
import market.femi.models.USER_LIST_PERSONAL_STRIDE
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
    var user: UserListIdRef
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
    }

fun createRealUserService(kv: KvService, http: HttpService): UserService = RealUserService(kv, http)

class RealUserService(
    private val kv: KvService,
    private val http: HttpService,
    private val log: LogService = createRealLogService("RealUserService"),
    private val url: String = "${kv.apiUrl}/api/user",
) : UserService {

    override var user by mutableStateOf(UserListIdRef(ByteArray(0)))

    }
