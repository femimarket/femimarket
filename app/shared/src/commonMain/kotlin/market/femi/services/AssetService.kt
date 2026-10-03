package market.femi.services

import io.ktor.client.request.forms.InputProvider
import io.ktor.client.request.forms.formData
import io.ktor.client.request.forms.submitFormWithBinaryData
import io.ktor.client.request.get
import io.ktor.client.request.header
import io.ktor.client.request.patch
import io.ktor.client.request.setBody
import io.ktor.client.statement.bodyAsText
import io.ktor.client.statement.readRawBytes
import io.ktor.http.ContentType
import io.ktor.http.HttpMethod
import io.ktor.http.contentType
import io.ktor.http.isSuccess
import io.ktor.utils.io.core.ByteReadPacket
import market.femi.models.AssetListFileRef
import market.femi.models.writeLongLe

interface AssetService {
    object ListFile {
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
        const val OPS_ASSET_TYPE_EQ: ULong = 0x40uL
        const val OPS_ASSET_TYPE_GT: ULong = 0x80uL
        const val OPS_ASSET_TYPE_GTE: ULong = 0xC0uL
        const val OPS_ASSET_TYPE_LT: ULong = 0x100uL
        const val OPS_ASSET_TYPE_LTE: ULong = 0x140uL
        const val OPS_MIME_EQ: ULong = 0x200uL
        const val OPS_MIME_GT: ULong = 0x400uL
        const val OPS_MIME_GTE: ULong = 0x600uL
        const val OPS_MIME_LT: ULong = 0x800uL
        const val OPS_MIME_LTE: ULong = 0xA00uL
        const val OPS_PERMISSION_EQ: ULong = 0x1000uL
        const val OPS_PERMISSION_GT: ULong = 0x2000uL
        const val OPS_PERMISSION_GTE: ULong = 0x3000uL
        const val OPS_PERMISSION_LT: ULong = 0x4000uL
        const val OPS_PERMISSION_LTE: ULong = 0x5000uL
    }
    suspend fun listFile(
        namespace: String,
        id: Long = 0,
        userId: Long = 0,
        assetType: UByte = 0u,
        mime: UByte = 0u,
        permission: UByte = 0u,
        ops: ULong = 0uL,
    ): AssetListFileRef
    suspend fun createListFile(
        namespace: String,
        bytes: ByteArray,
        password: String? = null,
    ): AssetListFileRef
    suspend fun updateListFile(
        namespace: String,
        id: Long,
        bytes: ByteArray,
    )
    suspend fun patchListFileUserId(
        namespace: String,
        id: Long,
        userId: Long,
    )
    suspend fun patchListFileAssetType(
        namespace: String,
        id: Long,
        assetType: UByte,
    )
    suspend fun patchListFileMime(
        namespace: String,
        id: Long,
        mime: UByte,
    )
    suspend fun patchListFilePermission(
        namespace: String,
        id: Long,
        permission: UByte,
    )
}

fun createRealAssetService(kv: KvService, http: HttpService): AssetService = RealAssetService(kv, http)

class RealAssetService(
    private val kv: KvService,
    private val http: HttpService,
    private val log: LogService = createRealLogService("RealAssetService"),
    private val url: String = kv.apiUrl,
) : AssetService {

    override suspend fun listFile(
        namespace: String,
        id: Long,
        userId: Long,
        assetType: UByte,
        mime: UByte,
        permission: UByte,
        ops: ULong,
    ): AssetListFileRef {
        val filter = ByteArray(64)
        filter.writeLongLe(0, id)
        filter.writeLongLe(16, userId)
        filter[24] = assetType.toByte()
        filter[25] = mime.toByte()
        filter[26] = permission.toByte()
        filter.writeLongLe(8, ops.toLong())
        val response = http.client.get("$url/api/$namespace/asset/list-file") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[listFile] ${response.status}: $reason" }
            error("[listFile] ${response.status}: $reason")
        }
        return AssetListFileRef(response.readRawBytes())
    }

    override suspend fun createListFile(
        namespace: String,
        bytes: ByteArray,
        password: String?,
    ): AssetListFileRef {
        val response = http.client.submitFormWithBinaryData(
            url = "$url/api/$namespace/asset/list-file",
            formData = formData {
                if (password != null) append("password", password)
                append(
                    "file",
                    InputProvider(bytes.size.toLong()) { ByteReadPacket(bytes) },
                )
            },
        ) {
            method = HttpMethod.Post
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[createListFile] ${response.status}: $reason" }
            error("[createListFile] ${response.status}: $reason")
        }
        return AssetListFileRef(response.readRawBytes())
    }

    override suspend fun updateListFile(
        namespace: String,
        id: Long,
        bytes: ByteArray,
    ) {
        val response = http.client.submitFormWithBinaryData(
            url = "$url/api/$namespace/asset/list-file",
            formData = formData {
                append("id", id.toString())
                append(
                    "file",
                    InputProvider(bytes.size.toLong()) { ByteReadPacket(bytes) },
                )
            },
        ) {
            method = HttpMethod.Put
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[updateListFile] ${response.status}: $reason" }
            error("[updateListFile] ${response.status}: $reason")
        }
    }

    override suspend fun patchListFileUserId(
        namespace: String,
        id: Long,
        userId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, userId)
        val response = http.client.patch("$url/api/$namespace/asset/list-file/user-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListFileUserId] ${response.status}: $reason" }
            error("[patchListFileUserId] ${response.status}: $reason")
        }
    }

    override suspend fun patchListFileAssetType(
        namespace: String,
        id: Long,
        assetType: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = assetType.toByte()
        val response = http.client.patch("$url/api/$namespace/asset/list-file/asset-type") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListFileAssetType] ${response.status}: $reason" }
            error("[patchListFileAssetType] ${response.status}: $reason")
        }
    }

    override suspend fun patchListFileMime(
        namespace: String,
        id: Long,
        mime: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = mime.toByte()
        val response = http.client.patch("$url/api/$namespace/asset/list-file/mime") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListFileMime] ${response.status}: $reason" }
            error("[patchListFileMime] ${response.status}: $reason")
        }
    }

    override suspend fun patchListFilePermission(
        namespace: String,
        id: Long,
        permission: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = permission.toByte()
        val response = http.client.patch("$url/api/$namespace/asset/list-file/permission") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListFilePermission] ${response.status}: $reason" }
            error("[patchListFilePermission] ${response.status}: $reason")
        }
    }
}
