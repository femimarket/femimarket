package market.femi.services

import io.ktor.client.request.forms.InputProvider
import io.ktor.client.request.forms.formData
import io.ktor.client.request.forms.submitFormWithBinaryData
import io.ktor.client.request.get
import io.ktor.client.request.header
import io.ktor.client.request.patch
import io.ktor.client.request.put
import io.ktor.client.request.setBody
import io.ktor.client.statement.readRawBytes
import io.ktor.http.ContentType
import io.ktor.http.Headers
import io.ktor.http.HttpHeaders
import io.ktor.http.contentType
import io.ktor.http.isSuccess
import io.ktor.utils.io.core.ByteReadPacket
import market.femi.models.AssetListFileRef
import market.femi.models.writeLongLe
import market.femi.models.writeText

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
        const val OPS_NAME_EQ: ULong = 0x200uL
        const val OPS_NAME_STARTS_WITH: ULong = 0xC00uL
        const val OPS_NAME_CONTAINS: ULong = 0xE00uL
    }
    suspend fun listFile(
        id: Long = 0,
        userId: Long = 0,
        assetType: UByte = 0u,
        name: String = "",
        ops: ULong = 0uL,
    ): AssetListFileRef
    suspend fun createListFile(
        name: String,
        bytes: ByteArray,
    ): AssetListFileRef
    suspend fun updateListFile(
        id: Long,
        userId: Long,
        assetType: UByte,
        name: String,
    )
    suspend fun patchListFileUserId(
        id: Long,
        userId: Long,
    )
    suspend fun patchListFileAssetType(
        id: Long,
        assetType: UByte,
    )
    suspend fun patchListFileName(
        id: Long,
        name: String,
    )
}

fun createRealAssetService(kv: KvService, http: HttpService): AssetService = RealAssetService(kv, http)

class RealAssetService(
    private val kv: KvService,
    private val http: HttpService,
    private val log: LogService = createRealLogService("RealAssetService"),
    private val url: String = "${kv.apiUrl}/api/asset",
) : AssetService {

    override suspend fun listFile(
        id: Long,
        userId: Long,
        assetType: UByte,
        name: String,
        ops: ULong,
    ): AssetListFileRef {
        val filter = ByteArray(64)
        filter.writeLongLe(0, id)
        filter.writeLongLe(16, userId)
        filter[24] = assetType.toByte()
        filter.writeText(25, 39, name)
        filter.writeLongLe(8, ops.toLong())
        val response = http.client.get("$url/list-file") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            log.e { "[listFile] ${response.status}" }
            error("[listFile] ${response.status}")
        }
        return AssetListFileRef(response.readRawBytes())
    }

    override suspend fun createListFile(
        name: String,
        bytes: ByteArray,
    ): AssetListFileRef {
        val response = http.client.submitFormWithBinaryData(
            url = "$url/list-file",
            formData = formData {
                append(
                    "file",
                    InputProvider(bytes.size.toLong()) { ByteReadPacket(bytes) },
                    Headers.build { append(HttpHeaders.ContentDisposition, "filename=\"$name\"") },
                )
            },
        )
        if (!response.status.isSuccess()) {
            log.e { "[createListFile] ${response.status}" }
            error("[createListFile] ${response.status}")
        }
        return AssetListFileRef(response.readRawBytes())
    }

    override suspend fun updateListFile(
        id: Long,
        userId: Long,
        assetType: UByte,
        name: String,
    ) {
        val body = ByteArray(64)
        body.writeLongLe(0, id)
        body.writeLongLe(16, userId)
        body[24] = assetType.toByte()
        body.writeText(25, 39, name)
        val response = http.client.put("$url/list-file") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListFile] ${response.status}" }
            error("[updateListFile] ${response.status}")
        }
    }

    override suspend fun patchListFileUserId(
        id: Long,
        userId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, userId)
        val response = http.client.patch("$url/list-file/user-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListFileUserId] ${response.status}" }
            error("[patchListFileUserId] ${response.status}")
        }
    }

    override suspend fun patchListFileAssetType(
        id: Long,
        assetType: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = assetType.toByte()
        val response = http.client.patch("$url/list-file/asset-type") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListFileAssetType] ${response.status}" }
            error("[patchListFileAssetType] ${response.status}")
        }
    }

    override suspend fun patchListFileName(
        id: Long,
        name: String,
    ) {
        val body = ByteArray(47)
        body.writeLongLe(0, id)
        body.writeText(8, 39, name)
        val response = http.client.patch("$url/list-file/name") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListFileName] ${response.status}" }
            error("[patchListFileName] ${response.status}")
        }
    }
}
