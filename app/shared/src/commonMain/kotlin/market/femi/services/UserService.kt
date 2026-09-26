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
import market.femi.models.UserListAddressRef
import market.femi.models.UserListCredRef
import market.femi.models.UserListIdRef
import market.femi.models.UserListMetaRef
import market.femi.models.UserListOrgLinkRef
import market.femi.models.UserListOrgRef
import market.femi.models.UserListPersonalRef
import market.femi.models.UserCreateCompanyRef
import market.femi.models.UserCreateServiceUserRef
import market.femi.models.UserUpdateAddressRef
import market.femi.models.UserUpdateDateOfBirthRef
import market.femi.models.writeLongLe

interface UserService {
    var user: UserListUserRef
    suspend fun createCompany(firstName: String, reason: String): UserListUserRef
    suspend fun createServiceUser(firstName: String, lastName: String): UserListUserRef
    suspend fun getUser(id: Long): UserListUserRef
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
    suspend fun listUser(): UserListUserRef
    suspend fun listAddress(): UserListAddressRef
    suspend fun listCred(): UserListCredRef
    suspend fun listId(): UserListIdRef
    suspend fun listMeta(): UserListMetaRef
    suspend fun listOrg(): UserListOrgRef
    suspend fun listOrgLink(): UserListOrgLinkRef
    suspend fun listPersonal(): UserListPersonalRef
    }

fun createRealUserService(kv: KvService, http: HttpService): UserService = RealUserService(kv, http)

class RealUserService(
    private val kv: KvService,
    private val http: HttpService,
    private val log: LogService = createRealLogService("RealUserService"),
    private val url: String = "${kv.apiUrl}/api/user",
) : UserService {

    override var user by mutableStateOf(UserListUserRef(ByteArray(0)))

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

    override suspend fun getUser(id: Long): UserListUserRef {
        val response = http.client.get("$url/get-user/$id")
        if (!response.status.isSuccess()) {
            log.e { "[getUser] ${response.status}" }
            error("[getUser] ${response.status}")
        }
        return UserListUserRef(response.readRawBytes())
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

    override suspend fun listAddress(): UserListAddressRef {
        val response = http.client.get("$url/list-address")
        if (!response.status.isSuccess()) {
            log.e { "[listAddress] ${response.status}" }
            error("[listAddress] ${response.status}")
        }
        return UserListAddressRef(response.readRawBytes())
    }

    override suspend fun listCred(): UserListCredRef {
        val response = http.client.get("$url/list-cred")
        if (!response.status.isSuccess()) {
            log.e { "[listCred] ${response.status}" }
            error("[listCred] ${response.status}")
        }
        return UserListCredRef(response.readRawBytes())
    }

    override suspend fun listId(): UserListIdRef {
        val response = http.client.get("$url/list-id")
        if (!response.status.isSuccess()) {
            log.e { "[listId] ${response.status}" }
            error("[listId] ${response.status}")
        }
        return UserListIdRef(response.readRawBytes())
    }

    override suspend fun listMeta(): UserListMetaRef {
        val response = http.client.get("$url/list-meta")
        if (!response.status.isSuccess()) {
            log.e { "[listMeta] ${response.status}" }
            error("[listMeta] ${response.status}")
        }
        return UserListMetaRef(response.readRawBytes())
    }

    override suspend fun listOrg(): UserListOrgRef {
        val response = http.client.get("$url/list-org")
        if (!response.status.isSuccess()) {
            log.e { "[listOrg] ${response.status}" }
            error("[listOrg] ${response.status}")
        }
        return UserListOrgRef(response.readRawBytes())
    }

    override suspend fun listOrgLink(): UserListOrgLinkRef {
        val response = http.client.get("$url/list-org-link")
        if (!response.status.isSuccess()) {
            log.e { "[listOrgLink] ${response.status}" }
            error("[listOrgLink] ${response.status}")
        }
        return UserListOrgLinkRef(response.readRawBytes())
    }

    override suspend fun listPersonal(): UserListPersonalRef {
        val response = http.client.get("$url/list-personal")
        if (!response.status.isSuccess()) {
            log.e { "[listPersonal] ${response.status}" }
            error("[listPersonal] ${response.status}")
        }
        return UserListPersonalRef(response.readRawBytes())
    }

    override suspend fun listUser(): UserListUserRef {
        val response = http.client.get("$url/list-user")
        if (!response.status.isSuccess()) {
            log.e { "[listUser] ${response.status}" }
            error("[listUser] ${response.status}")
        }
        return UserListUserRef(response.readRawBytes())
    }

    }
