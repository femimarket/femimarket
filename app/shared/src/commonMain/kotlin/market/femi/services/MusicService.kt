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
import market.femi.models.MUSIC_LIST_ASSET_LINK_RECORD_STRIDE
import market.femi.models.MUSIC_LIST_ASSET_RECORD_STRIDE
import market.femi.models.MUSIC_LIST_LINE_RECORD_STRIDE
import market.femi.models.MUSIC_LIST_LYRICS_RECORD_STRIDE
import market.femi.models.MusicCreateLyricsRef
import market.femi.models.MusicListAssetLinkRef
import market.femi.models.MusicListAssetRef
import market.femi.models.MusicListLineRef
import market.femi.models.MusicListLyricsRef
import market.femi.models.readLongLe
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
    suspend fun createListAsset(userId: Long, assetType: UByte, name: String): MusicListAssetRef
    suspend fun updateListAsset(id: Long, userId: Long, assetType: UByte, name: String)
    suspend fun patchListAssetUserId(id: Long, userId: Long)
    suspend fun patchListAssetAssetType(id: Long, assetType: UByte)
    suspend fun patchListAssetName(id: Long, name: String)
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
    suspend fun createListAssetLink(aId: Long, bId: Long): MusicListAssetLinkRef
    suspend fun updateListAssetLink(id: Long, aId: Long, bId: Long)
    suspend fun patchListAssetLinkAId(id: Long, aId: Long)
    suspend fun patchListAssetLinkBId(id: Long, bId: Long)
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
    suspend fun createListLyrics(assetId: Long, lyricsId: Long): MusicListLyricsRef
    suspend fun updateListLyrics(id: Long, assetId: Long, lyricsId: Long)
    suspend fun patchListLyricsAssetId(id: Long, assetId: Long)
    suspend fun patchListLyricsLyricsId(id: Long, lyricsId: Long)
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
    }
    suspend fun listLine(
        id: Long = 0,
        lyricsId: Long = 0,
        text: String = "",
        ops: ULong = 0uL,
    ): MusicListLineRef
    suspend fun createListLine(lyricsId: Long, text: String): MusicListLineRef
    suspend fun updateListLine(id: Long, lyricsId: Long, text: String)
    suspend fun patchListLineLyricsId(id: Long, lyricsId: Long)
    suspend fun patchListLineText(id: Long, text: String)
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
        val filter = MusicListAssetRef(ByteArray(MUSIC_LIST_ASSET_RECORD_STRIDE)).apply { write(id = id.toULong(), userId = userId.toULong(), assetType = assetType, name = name) }.bytes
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

    override suspend fun createListAsset(userId: Long, assetType: UByte, name: String): MusicListAssetRef {
        val response = http.client.post("$url/list-asset") {
            contentType(ContentType.Application.OctetStream)
            setBody(MusicListAssetRef(ByteArray(MUSIC_LIST_ASSET_RECORD_STRIDE)).apply { write(userId = userId.toULong(), assetType = assetType, name = name) }.bytes)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListAsset] ${response.status}" }
            error("[createListAsset] ${response.status}")
        }
        return MusicListAssetRef(response.readRawBytes())
    }

    override suspend fun updateListAsset(id: Long, userId: Long, assetType: UByte, name: String) {
        val response = http.client.put("$url/list-asset") {
            contentType(ContentType.Application.OctetStream)
            setBody(MusicListAssetRef(ByteArray(MUSIC_LIST_ASSET_RECORD_STRIDE)).apply { write(id = id.toULong(), userId = userId.toULong(), assetType = assetType, name = name) }.bytes)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListAsset] ${response.status}" }
            error("[updateListAsset] ${response.status}")
        }
    }

    override suspend fun patchListAssetUserId(id: Long, userId: Long) {
        val response = http.client.patch("$url/list-asset/user-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(16).apply { writeLongLe(0, id); writeLongLe(8, userId) })
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListAssetUserId] ${response.status}" }
            error("[patchListAssetUserId] ${response.status}")
        }
    }

    override suspend fun patchListAssetAssetType(id: Long, assetType: UByte) {
        val response = http.client.patch("$url/list-asset/asset-type") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(9).apply { writeLongLe(0, id); this[8] = assetType.toByte() })
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListAssetAssetType] ${response.status}" }
            error("[patchListAssetAssetType] ${response.status}")
        }
    }

    override suspend fun patchListAssetName(id: Long, name: String) {
        val response = http.client.patch("$url/list-asset/name") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(47).apply { writeLongLe(0, id); writeText(8, 39, name) })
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
        val filter = MusicListAssetLinkRef(ByteArray(MUSIC_LIST_ASSET_LINK_RECORD_STRIDE)).apply { write(id = id.toULong(), aId = aId.toULong(), bId = bId.toULong()) }.bytes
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

    override suspend fun createListAssetLink(aId: Long, bId: Long): MusicListAssetLinkRef {
        val response = http.client.post("$url/list-asset-link") {
            contentType(ContentType.Application.OctetStream)
            setBody(MusicListAssetLinkRef(ByteArray(MUSIC_LIST_ASSET_LINK_RECORD_STRIDE)).apply { write(aId = aId.toULong(), bId = bId.toULong()) }.bytes)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListAssetLink] ${response.status}" }
            error("[createListAssetLink] ${response.status}")
        }
        return MusicListAssetLinkRef(response.readRawBytes())
    }

    override suspend fun updateListAssetLink(id: Long, aId: Long, bId: Long) {
        val response = http.client.put("$url/list-asset-link") {
            contentType(ContentType.Application.OctetStream)
            setBody(MusicListAssetLinkRef(ByteArray(MUSIC_LIST_ASSET_LINK_RECORD_STRIDE)).apply { write(id = id.toULong(), aId = aId.toULong(), bId = bId.toULong()) }.bytes)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListAssetLink] ${response.status}" }
            error("[updateListAssetLink] ${response.status}")
        }
    }

    override suspend fun patchListAssetLinkAId(id: Long, aId: Long) {
        val response = http.client.patch("$url/list-asset-link/a-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(16).apply { writeLongLe(0, id); writeLongLe(8, aId) })
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListAssetLinkAId] ${response.status}" }
            error("[patchListAssetLinkAId] ${response.status}")
        }
    }

    override suspend fun patchListAssetLinkBId(id: Long, bId: Long) {
        val response = http.client.patch("$url/list-asset-link/b-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(16).apply { writeLongLe(0, id); writeLongLe(8, bId) })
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
        val filter = MusicListLyricsRef(ByteArray(MUSIC_LIST_LYRICS_RECORD_STRIDE)).apply { write(id = id.toULong(), assetId = assetId.toULong(), lyricsId = lyricsId.toULong()) }.bytes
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

    override suspend fun createListLyrics(assetId: Long, lyricsId: Long): MusicListLyricsRef {
        val response = http.client.post("$url/list-lyrics") {
            contentType(ContentType.Application.OctetStream)
            setBody(MusicListLyricsRef(ByteArray(MUSIC_LIST_LYRICS_RECORD_STRIDE)).apply { write(assetId = assetId.toULong(), lyricsId = lyricsId.toULong()) }.bytes)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListLyrics] ${response.status}" }
            error("[createListLyrics] ${response.status}")
        }
        return MusicListLyricsRef(response.readRawBytes())
    }

    override suspend fun updateListLyrics(id: Long, assetId: Long, lyricsId: Long) {
        val response = http.client.put("$url/list-lyrics") {
            contentType(ContentType.Application.OctetStream)
            setBody(MusicListLyricsRef(ByteArray(MUSIC_LIST_LYRICS_RECORD_STRIDE)).apply { write(id = id.toULong(), assetId = assetId.toULong(), lyricsId = lyricsId.toULong()) }.bytes)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListLyrics] ${response.status}" }
            error("[updateListLyrics] ${response.status}")
        }
    }

    override suspend fun patchListLyricsAssetId(id: Long, assetId: Long) {
        val response = http.client.patch("$url/list-lyrics/asset-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(16).apply { writeLongLe(0, id); writeLongLe(8, assetId) })
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListLyricsAssetId] ${response.status}" }
            error("[patchListLyricsAssetId] ${response.status}")
        }
    }

    override suspend fun patchListLyricsLyricsId(id: Long, lyricsId: Long) {
        val response = http.client.patch("$url/list-lyrics/lyrics-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(16).apply { writeLongLe(0, id); writeLongLe(8, lyricsId) })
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
        ops: ULong,
    ): MusicListLineRef {
        val filter = MusicListLineRef(ByteArray(MUSIC_LIST_LINE_RECORD_STRIDE)).apply { write(id = id.toULong(), lyricsId = lyricsId.toULong(), text = text) }.bytes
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

    override suspend fun createListLine(lyricsId: Long, text: String): MusicListLineRef {
        val response = http.client.post("$url/list-line") {
            contentType(ContentType.Application.OctetStream)
            setBody(MusicListLineRef(ByteArray(MUSIC_LIST_LINE_RECORD_STRIDE)).apply { write(lyricsId = lyricsId.toULong(), text = text) }.bytes)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListLine] ${response.status}" }
            error("[createListLine] ${response.status}")
        }
        return MusicListLineRef(response.readRawBytes())
    }

    override suspend fun updateListLine(id: Long, lyricsId: Long, text: String) {
        val response = http.client.put("$url/list-line") {
            contentType(ContentType.Application.OctetStream)
            setBody(MusicListLineRef(ByteArray(MUSIC_LIST_LINE_RECORD_STRIDE)).apply { write(id = id.toULong(), lyricsId = lyricsId.toULong(), text = text) }.bytes)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListLine] ${response.status}" }
            error("[updateListLine] ${response.status}")
        }
    }

    override suspend fun patchListLineLyricsId(id: Long, lyricsId: Long) {
        val response = http.client.patch("$url/list-line/lyrics-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(16).apply { writeLongLe(0, id); writeLongLe(8, lyricsId) })
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListLineLyricsId] ${response.status}" }
            error("[patchListLineLyricsId] ${response.status}")
        }
    }

    override suspend fun patchListLineText(id: Long, text: String) {
        val response = http.client.patch("$url/list-line/text") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(24).apply { writeLongLe(0, id); writeText(8, 16, text) })
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListLineText] ${response.status}" }
            error("[patchListLineText] ${response.status}")
        }
    }

    }
