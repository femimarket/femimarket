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
    }

fun createRealMusicService(kv: KvService, http: HttpService): MusicService = RealMusicService(kv, http)

class RealMusicService(
    private val kv: KvService,
    private val http: HttpService,
    private val log: LogService = createRealLogService("RealMusicService"),
    private val url: String = "${kv.apiUrl}/api/music",
) : MusicService {

    }
