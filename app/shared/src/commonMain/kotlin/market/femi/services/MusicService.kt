package market.femi.services

import io.ktor.client.request.forms.InputProvider
import io.ktor.client.request.forms.formData
import io.ktor.client.request.forms.submitFormWithBinaryData
import io.ktor.client.request.get
import io.ktor.client.request.header
import io.ktor.client.request.patch
import io.ktor.client.request.post
import io.ktor.client.request.put
import io.ktor.client.request.setBody
import io.ktor.client.statement.readRawBytes
import io.ktor.http.ContentType
import io.ktor.http.Headers
import io.ktor.http.HttpHeaders
import io.ktor.http.contentType
import io.ktor.http.isSuccess
import io.ktor.utils.io.core.ByteReadPacket
import market.femi.models.MusicListAnnotationRef
import market.femi.models.MusicListAssetLinkRef
import market.femi.models.MusicListAssetRef
import market.femi.models.MusicListGenreRef
import market.femi.models.MusicListLineRef
import market.femi.models.MusicListLyricsRef
import market.femi.models.writeLongLe
import market.femi.models.writeText

interface MusicService {
    object ListAsset {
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
    suspend fun listAsset(
        id: Long = 0,
        userId: Long = 0,
        assetType: UByte = 0u,
        name: String = "",
        ops: ULong = 0uL,
    ): MusicListAssetRef
    suspend fun createListAsset(
        name: String,
        bytes: ByteArray,
    ): MusicListAssetRef
    suspend fun updateListAsset(
        id: Long,
        userId: Long,
        assetType: UByte,
        name: String,
    )
    suspend fun patchListAssetUserId(
        id: Long,
        userId: Long,
    )
    suspend fun patchListAssetAssetType(
        id: Long,
        assetType: UByte,
    )
    suspend fun patchListAssetName(
        id: Long,
        name: String,
    )
    object ListAssetLink {
        const val OPS_ID_EQ: ULong = 0x1uL
        const val OPS_ID_GT: ULong = 0x2uL
        const val OPS_ID_GTE: ULong = 0x3uL
        const val OPS_ID_LT: ULong = 0x4uL
        const val OPS_ID_LTE: ULong = 0x5uL
        const val OPS_A_ID_EQ: ULong = 0x8uL
        const val OPS_A_ID_GT: ULong = 0x10uL
        const val OPS_A_ID_GTE: ULong = 0x18uL
        const val OPS_A_ID_LT: ULong = 0x20uL
        const val OPS_A_ID_LTE: ULong = 0x28uL
        const val OPS_B_ID_EQ: ULong = 0x40uL
        const val OPS_B_ID_GT: ULong = 0x80uL
        const val OPS_B_ID_GTE: ULong = 0xC0uL
        const val OPS_B_ID_LT: ULong = 0x100uL
        const val OPS_B_ID_LTE: ULong = 0x140uL
    }
    suspend fun listAssetLink(
        id: Long = 0,
        aId: Long = 0,
        bId: Long = 0,
        ops: ULong = 0uL,
    ): MusicListAssetLinkRef
    suspend fun createListAssetLink(
        aId: Long,
        bId: Long,
    ): MusicListAssetLinkRef
    suspend fun updateListAssetLink(
        id: Long,
        aId: Long,
        bId: Long,
    )
    suspend fun patchListAssetLinkAId(
        id: Long,
        aId: Long,
    )
    suspend fun patchListAssetLinkBId(
        id: Long,
        bId: Long,
    )
    object ListLyrics {
        const val OPS_ID_EQ: ULong = 0x1uL
        const val OPS_ID_GT: ULong = 0x2uL
        const val OPS_ID_GTE: ULong = 0x3uL
        const val OPS_ID_LT: ULong = 0x4uL
        const val OPS_ID_LTE: ULong = 0x5uL
        const val OPS_ASSET_ID_EQ: ULong = 0x8uL
        const val OPS_ASSET_ID_GT: ULong = 0x10uL
        const val OPS_ASSET_ID_GTE: ULong = 0x18uL
        const val OPS_ASSET_ID_LT: ULong = 0x20uL
        const val OPS_ASSET_ID_LTE: ULong = 0x28uL
        const val OPS_LYRICS_ID_EQ: ULong = 0x40uL
        const val OPS_LYRICS_ID_GT: ULong = 0x80uL
        const val OPS_LYRICS_ID_GTE: ULong = 0xC0uL
        const val OPS_LYRICS_ID_LT: ULong = 0x100uL
        const val OPS_LYRICS_ID_LTE: ULong = 0x140uL
    }
    suspend fun listLyrics(
        id: Long = 0,
        assetId: Long = 0,
        lyricsId: Long = 0,
        ops: ULong = 0uL,
    ): MusicListLyricsRef
    suspend fun createListLyrics(
        assetId: Long,
        lyricsId: Long,
    ): MusicListLyricsRef
    suspend fun updateListLyrics(
        id: Long,
        assetId: Long,
        lyricsId: Long,
    )
    suspend fun patchListLyricsAssetId(
        id: Long,
        assetId: Long,
    )
    suspend fun patchListLyricsLyricsId(
        id: Long,
        lyricsId: Long,
    )
    object ListLine {
        const val OPS_ID_EQ: ULong = 0x1uL
        const val OPS_ID_GT: ULong = 0x2uL
        const val OPS_ID_GTE: ULong = 0x3uL
        const val OPS_ID_LT: ULong = 0x4uL
        const val OPS_ID_LTE: ULong = 0x5uL
        const val OPS_LYRICS_ID_EQ: ULong = 0x8uL
        const val OPS_LYRICS_ID_GT: ULong = 0x10uL
        const val OPS_LYRICS_ID_GTE: ULong = 0x18uL
        const val OPS_LYRICS_ID_LT: ULong = 0x20uL
        const val OPS_LYRICS_ID_LTE: ULong = 0x28uL
        const val OPS_TEXT_EQ: ULong = 0x40uL
        const val OPS_TEXT_STARTS_WITH: ULong = 0x180uL
        const val OPS_TEXT_CONTAINS: ULong = 0x1C0uL
        const val OPS_FROM_ID_EQ: ULong = 0x200uL
        const val OPS_FROM_ID_GT: ULong = 0x400uL
        const val OPS_FROM_ID_GTE: ULong = 0x600uL
        const val OPS_FROM_ID_LT: ULong = 0x800uL
        const val OPS_FROM_ID_LTE: ULong = 0xA00uL
        const val OPS_SORT_EQ: ULong = 0x1000uL
        const val OPS_SORT_GT: ULong = 0x2000uL
        const val OPS_SORT_GTE: ULong = 0x3000uL
        const val OPS_SORT_LT: ULong = 0x4000uL
        const val OPS_SORT_LTE: ULong = 0x5000uL
    }
    suspend fun listLine(
        id: Long = 0,
        lyricsId: Long = 0,
        text: String = "",
        fromId: Long = 0,
        sort: ULong = 0uL,
        ops: ULong = 0uL,
    ): MusicListLineRef
    suspend fun createListLine(
        lyricsId: Long,
        text: String,
        fromId: Long,
        sort: ULong,
    ): MusicListLineRef
    suspend fun updateListLine(
        id: Long,
        lyricsId: Long,
        text: String,
        fromId: Long,
        sort: ULong,
    )
    suspend fun patchListLineLyricsId(
        id: Long,
        lyricsId: Long,
    )
    suspend fun patchListLineText(
        id: Long,
        text: String,
    )
    suspend fun patchListLineFromId(
        id: Long,
        fromId: Long,
    )
    suspend fun patchListLineSort(
        id: Long,
        sort: ULong,
    )
    object ListAnnotation {
        const val OPS_ID_EQ: ULong = 0x1uL
        const val OPS_ID_GT: ULong = 0x2uL
        const val OPS_ID_GTE: ULong = 0x3uL
        const val OPS_ID_LT: ULong = 0x4uL
        const val OPS_ID_LTE: ULong = 0x5uL
        const val OPS_LINE_ID_EQ: ULong = 0x8uL
        const val OPS_LINE_ID_GT: ULong = 0x10uL
        const val OPS_LINE_ID_GTE: ULong = 0x18uL
        const val OPS_LINE_ID_LT: ULong = 0x20uL
        const val OPS_LINE_ID_LTE: ULong = 0x28uL
        const val OPS_ANNOTATION_TYPE_EQ: ULong = 0x40uL
        const val OPS_ANNOTATION_TYPE_GT: ULong = 0x80uL
        const val OPS_ANNOTATION_TYPE_GTE: ULong = 0xC0uL
        const val OPS_ANNOTATION_TYPE_LT: ULong = 0x100uL
        const val OPS_ANNOTATION_TYPE_LTE: ULong = 0x140uL
        const val OPS_VALUE_EQ: ULong = 0x200uL
        const val OPS_VALUE_STARTS_WITH: ULong = 0xC00uL
        const val OPS_VALUE_CONTAINS: ULong = 0xE00uL
    }
    suspend fun listAnnotation(
        id: Long = 0,
        lineId: Long = 0,
        annotationType: UByte = 0u,
        value: String = "",
        ops: ULong = 0uL,
    ): MusicListAnnotationRef
    suspend fun createListAnnotation(
        lineId: Long,
        annotationType: UByte,
        value: String,
    ): MusicListAnnotationRef
    suspend fun updateListAnnotation(
        id: Long,
        lineId: Long,
        annotationType: UByte,
        value: String,
    )
    suspend fun patchListAnnotationLineId(
        id: Long,
        lineId: Long,
    )
    suspend fun patchListAnnotationAnnotationType(
        id: Long,
        annotationType: UByte,
    )
    suspend fun patchListAnnotationValue(
        id: Long,
        value: String,
    )
    object ListGenre {
        const val OPS_ID_EQ: ULong = 0x1uL
        const val OPS_ID_GT: ULong = 0x2uL
        const val OPS_ID_GTE: ULong = 0x3uL
        const val OPS_ID_LT: ULong = 0x4uL
        const val OPS_ID_LTE: ULong = 0x5uL
        const val OPS_VALUE_EQ: ULong = 0x8uL
        const val OPS_VALUE_STARTS_WITH: ULong = 0x30uL
        const val OPS_VALUE_CONTAINS: ULong = 0x38uL
    }
    suspend fun listGenre(
        id: Long = 0,
        value: String = "",
        ops: ULong = 0uL,
    ): MusicListGenreRef
    suspend fun createListGenre(
        value: String,
    ): MusicListGenreRef
    suspend fun updateListGenre(
        id: Long,
        value: String,
    )
    suspend fun patchListGenreValue(
        id: Long,
        value: String,
    )
}

fun createRealMusicService(kv: KvService, http: HttpService): MusicService = RealMusicService(kv, http)

class RealMusicService(
    private val kv: KvService,
    private val http: HttpService,
    private val log: LogService = createRealLogService("RealMusicService"),
    private val url: String = "${kv.apiUrl}/api/music",
) : MusicService {

    override suspend fun listAsset(
        id: Long,
        userId: Long,
        assetType: UByte,
        name: String,
        ops: ULong,
    ): MusicListAssetRef {
        val filter = ByteArray(64)
        filter.writeLongLe(0, id)
        filter.writeLongLe(16, userId)
        filter[24] = assetType.toByte()
        filter.writeText(25, 16, name)
        filter.writeLongLe(8, ops.toLong())
        val response = http.client.get("$url/list-asset") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            log.e { "[listAsset] ${response.status}" }
            error("[listAsset] ${response.status}")
        }
        return MusicListAssetRef(response.readRawBytes())
    }

    override suspend fun createListAsset(
        name: String,
        bytes: ByteArray,
    ): MusicListAssetRef {
        val response = http.client.submitFormWithBinaryData(
            url = "$url/list-asset",
            formData = formData {
                append(
                    "file",
                    InputProvider(bytes.size.toLong()) { ByteReadPacket(bytes) },
                    Headers.build { append(HttpHeaders.ContentDisposition, "filename=\"$name\"") },
                )
            },
        )
        if (!response.status.isSuccess()) {
            log.e { "[createListAsset] ${response.status}" }
            error("[createListAsset] ${response.status}")
        }
        return MusicListAssetRef(response.readRawBytes())
    }

    override suspend fun updateListAsset(
        id: Long,
        userId: Long,
        assetType: UByte,
        name: String,
    ) {
        val body = ByteArray(64)
        body.writeLongLe(0, id)
        body.writeLongLe(16, userId)
        body[24] = assetType.toByte()
        body.writeText(25, 16, name)
        val response = http.client.put("$url/list-asset") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListAsset] ${response.status}" }
            error("[updateListAsset] ${response.status}")
        }
    }

    override suspend fun patchListAssetUserId(
        id: Long,
        userId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, userId)
        val response = http.client.patch("$url/list-asset/user-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListAssetUserId] ${response.status}" }
            error("[patchListAssetUserId] ${response.status}")
        }
    }

    override suspend fun patchListAssetAssetType(
        id: Long,
        assetType: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = assetType.toByte()
        val response = http.client.patch("$url/list-asset/asset-type") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListAssetAssetType] ${response.status}" }
            error("[patchListAssetAssetType] ${response.status}")
        }
    }

    override suspend fun patchListAssetName(
        id: Long,
        name: String,
    ) {
        val body = ByteArray(24)
        body.writeLongLe(0, id)
        body.writeText(8, 16, name)
        val response = http.client.patch("$url/list-asset/name") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListAssetName] ${response.status}" }
            error("[patchListAssetName] ${response.status}")
        }
    }

    override suspend fun listAssetLink(
        id: Long,
        aId: Long,
        bId: Long,
        ops: ULong,
    ): MusicListAssetLinkRef {
        val filter = ByteArray(64)
        filter.writeLongLe(0, id)
        filter.writeLongLe(16, aId)
        filter.writeLongLe(24, bId)
        filter.writeLongLe(8, ops.toLong())
        val response = http.client.get("$url/list-asset-link") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            log.e { "[listAssetLink] ${response.status}" }
            error("[listAssetLink] ${response.status}")
        }
        return MusicListAssetLinkRef(response.readRawBytes())
    }

    override suspend fun createListAssetLink(
        aId: Long,
        bId: Long,
    ): MusicListAssetLinkRef {
        val body = ByteArray(64)
        body.writeLongLe(16, aId)
        body.writeLongLe(24, bId)
        val response = http.client.post("$url/list-asset-link") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListAssetLink] ${response.status}" }
            error("[createListAssetLink] ${response.status}")
        }
        return MusicListAssetLinkRef(response.readRawBytes())
    }

    override suspend fun updateListAssetLink(
        id: Long,
        aId: Long,
        bId: Long,
    ) {
        val body = ByteArray(64)
        body.writeLongLe(0, id)
        body.writeLongLe(16, aId)
        body.writeLongLe(24, bId)
        val response = http.client.put("$url/list-asset-link") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListAssetLink] ${response.status}" }
            error("[updateListAssetLink] ${response.status}")
        }
    }

    override suspend fun patchListAssetLinkAId(
        id: Long,
        aId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, aId)
        val response = http.client.patch("$url/list-asset-link/a-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListAssetLinkAId] ${response.status}" }
            error("[patchListAssetLinkAId] ${response.status}")
        }
    }

    override suspend fun patchListAssetLinkBId(
        id: Long,
        bId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, bId)
        val response = http.client.patch("$url/list-asset-link/b-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListAssetLinkBId] ${response.status}" }
            error("[patchListAssetLinkBId] ${response.status}")
        }
    }

    override suspend fun listLyrics(
        id: Long,
        assetId: Long,
        lyricsId: Long,
        ops: ULong,
    ): MusicListLyricsRef {
        val filter = ByteArray(64)
        filter.writeLongLe(0, id)
        filter.writeLongLe(16, assetId)
        filter.writeLongLe(24, lyricsId)
        filter.writeLongLe(8, ops.toLong())
        val response = http.client.get("$url/list-lyrics") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            log.e { "[listLyrics] ${response.status}" }
            error("[listLyrics] ${response.status}")
        }
        return MusicListLyricsRef(response.readRawBytes())
    }

    override suspend fun createListLyrics(
        assetId: Long,
        lyricsId: Long,
    ): MusicListLyricsRef {
        val body = ByteArray(64)
        body.writeLongLe(16, assetId)
        body.writeLongLe(24, lyricsId)
        val response = http.client.post("$url/list-lyrics") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListLyrics] ${response.status}" }
            error("[createListLyrics] ${response.status}")
        }
        return MusicListLyricsRef(response.readRawBytes())
    }

    override suspend fun updateListLyrics(
        id: Long,
        assetId: Long,
        lyricsId: Long,
    ) {
        val body = ByteArray(64)
        body.writeLongLe(0, id)
        body.writeLongLe(16, assetId)
        body.writeLongLe(24, lyricsId)
        val response = http.client.put("$url/list-lyrics") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListLyrics] ${response.status}" }
            error("[updateListLyrics] ${response.status}")
        }
    }

    override suspend fun patchListLyricsAssetId(
        id: Long,
        assetId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, assetId)
        val response = http.client.patch("$url/list-lyrics/asset-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListLyricsAssetId] ${response.status}" }
            error("[patchListLyricsAssetId] ${response.status}")
        }
    }

    override suspend fun patchListLyricsLyricsId(
        id: Long,
        lyricsId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, lyricsId)
        val response = http.client.patch("$url/list-lyrics/lyrics-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListLyricsLyricsId] ${response.status}" }
            error("[patchListLyricsLyricsId] ${response.status}")
        }
    }

    override suspend fun listLine(
        id: Long,
        lyricsId: Long,
        text: String,
        fromId: Long,
        sort: ULong,
        ops: ULong,
    ): MusicListLineRef {
        val filter = ByteArray(64)
        filter.writeLongLe(0, id)
        filter.writeLongLe(16, lyricsId)
        filter.writeText(24, 16, text)
        filter.writeLongLe(40, fromId)
        filter.writeLongLe(48, sort.toLong())
        filter.writeLongLe(8, ops.toLong())
        val response = http.client.get("$url/list-line") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            log.e { "[listLine] ${response.status}" }
            error("[listLine] ${response.status}")
        }
        return MusicListLineRef(response.readRawBytes())
    }

    override suspend fun createListLine(
        lyricsId: Long,
        text: String,
        fromId: Long,
        sort: ULong,
    ): MusicListLineRef {
        val body = ByteArray(64)
        body.writeLongLe(16, lyricsId)
        body.writeText(24, 16, text)
        body.writeLongLe(40, fromId)
        body.writeLongLe(48, sort.toLong())
        val response = http.client.post("$url/list-line") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListLine] ${response.status}" }
            error("[createListLine] ${response.status}")
        }
        return MusicListLineRef(response.readRawBytes())
    }

    override suspend fun updateListLine(
        id: Long,
        lyricsId: Long,
        text: String,
        fromId: Long,
        sort: ULong,
    ) {
        val body = ByteArray(64)
        body.writeLongLe(0, id)
        body.writeLongLe(16, lyricsId)
        body.writeText(24, 16, text)
        body.writeLongLe(40, fromId)
        body.writeLongLe(48, sort.toLong())
        val response = http.client.put("$url/list-line") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListLine] ${response.status}" }
            error("[updateListLine] ${response.status}")
        }
    }

    override suspend fun patchListLineLyricsId(
        id: Long,
        lyricsId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, lyricsId)
        val response = http.client.patch("$url/list-line/lyrics-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListLineLyricsId] ${response.status}" }
            error("[patchListLineLyricsId] ${response.status}")
        }
    }

    override suspend fun patchListLineText(
        id: Long,
        text: String,
    ) {
        val body = ByteArray(24)
        body.writeLongLe(0, id)
        body.writeText(8, 16, text)
        val response = http.client.patch("$url/list-line/text") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListLineText] ${response.status}" }
            error("[patchListLineText] ${response.status}")
        }
    }

    override suspend fun patchListLineFromId(
        id: Long,
        fromId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, fromId)
        val response = http.client.patch("$url/list-line/from-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListLineFromId] ${response.status}" }
            error("[patchListLineFromId] ${response.status}")
        }
    }

    override suspend fun patchListLineSort(
        id: Long,
        sort: ULong,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, sort.toLong())
        val response = http.client.patch("$url/list-line/sort") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListLineSort] ${response.status}" }
            error("[patchListLineSort] ${response.status}")
        }
    }

    override suspend fun listAnnotation(
        id: Long,
        lineId: Long,
        annotationType: UByte,
        value: String,
        ops: ULong,
    ): MusicListAnnotationRef {
        val filter = ByteArray(64)
        filter.writeLongLe(0, id)
        filter.writeLongLe(16, lineId)
        filter[24] = annotationType.toByte()
        filter.writeText(25, 39, value)
        filter.writeLongLe(8, ops.toLong())
        val response = http.client.get("$url/list-annotation") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            log.e { "[listAnnotation] ${response.status}" }
            error("[listAnnotation] ${response.status}")
        }
        return MusicListAnnotationRef(response.readRawBytes())
    }

    override suspend fun createListAnnotation(
        lineId: Long,
        annotationType: UByte,
        value: String,
    ): MusicListAnnotationRef {
        val body = ByteArray(64)
        body.writeLongLe(16, lineId)
        body[24] = annotationType.toByte()
        body.writeText(25, 39, value)
        val response = http.client.post("$url/list-annotation") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListAnnotation] ${response.status}" }
            error("[createListAnnotation] ${response.status}")
        }
        return MusicListAnnotationRef(response.readRawBytes())
    }

    override suspend fun updateListAnnotation(
        id: Long,
        lineId: Long,
        annotationType: UByte,
        value: String,
    ) {
        val body = ByteArray(64)
        body.writeLongLe(0, id)
        body.writeLongLe(16, lineId)
        body[24] = annotationType.toByte()
        body.writeText(25, 39, value)
        val response = http.client.put("$url/list-annotation") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListAnnotation] ${response.status}" }
            error("[updateListAnnotation] ${response.status}")
        }
    }

    override suspend fun patchListAnnotationLineId(
        id: Long,
        lineId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, lineId)
        val response = http.client.patch("$url/list-annotation/line-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListAnnotationLineId] ${response.status}" }
            error("[patchListAnnotationLineId] ${response.status}")
        }
    }

    override suspend fun patchListAnnotationAnnotationType(
        id: Long,
        annotationType: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = annotationType.toByte()
        val response = http.client.patch("$url/list-annotation/annotation-type") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListAnnotationAnnotationType] ${response.status}" }
            error("[patchListAnnotationAnnotationType] ${response.status}")
        }
    }

    override suspend fun patchListAnnotationValue(
        id: Long,
        value: String,
    ) {
        val body = ByteArray(47)
        body.writeLongLe(0, id)
        body.writeText(8, 39, value)
        val response = http.client.patch("$url/list-annotation/value") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListAnnotationValue] ${response.status}" }
            error("[patchListAnnotationValue] ${response.status}")
        }
    }

    override suspend fun listGenre(
        id: Long,
        value: String,
        ops: ULong,
    ): MusicListGenreRef {
        val filter = ByteArray(64)
        filter.writeLongLe(0, id)
        filter.writeText(16, 32, value)
        filter.writeLongLe(8, ops.toLong())
        val response = http.client.get("$url/list-genre") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            log.e { "[listGenre] ${response.status}" }
            error("[listGenre] ${response.status}")
        }
        return MusicListGenreRef(response.readRawBytes())
    }

    override suspend fun createListGenre(
        value: String,
    ): MusicListGenreRef {
        val body = ByteArray(64)
        body.writeText(16, 32, value)
        val response = http.client.post("$url/list-genre") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListGenre] ${response.status}" }
            error("[createListGenre] ${response.status}")
        }
        return MusicListGenreRef(response.readRawBytes())
    }

    override suspend fun updateListGenre(
        id: Long,
        value: String,
    ) {
        val body = ByteArray(64)
        body.writeLongLe(0, id)
        body.writeText(16, 32, value)
        val response = http.client.put("$url/list-genre") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListGenre] ${response.status}" }
            error("[updateListGenre] ${response.status}")
        }
    }

    override suspend fun patchListGenreValue(
        id: Long,
        value: String,
    ) {
        val body = ByteArray(40)
        body.writeLongLe(0, id)
        body.writeText(8, 32, value)
        val response = http.client.patch("$url/list-genre/value") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListGenreValue] ${response.status}" }
            error("[patchListGenreValue] ${response.status}")
        }
    }
}
