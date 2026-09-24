package market.femi.services

import io.ktor.client.request.forms.InputProvider
import io.ktor.client.request.forms.formData
import io.ktor.client.request.forms.submitFormWithBinaryData
import io.ktor.client.request.get
import io.ktor.client.request.post
import io.ktor.client.request.setBody
import io.ktor.client.statement.readRawBytes
import io.ktor.http.ContentType
import io.ktor.http.Headers
import io.ktor.http.HttpHeaders
import io.ktor.http.contentType
import io.ktor.http.isSuccess
import io.ktor.utils.io.core.ByteReadPacket
import market.femi.models.MusicCreateAssetLinkRef
import market.femi.models.MusicCreateLyricsRef
import market.femi.models.MusicListAssetLinkRef
import market.femi.models.MusicListAssetRef
import market.femi.models.MusicListLyricsRef
import market.femi.models.readLongLe
import market.femi.models.writeLongLe

interface MusicService {
    suspend fun listAsset(): MusicListAssetRef
    suspend fun listAssetLink(): MusicListAssetLinkRef
    suspend fun listLyrics(): MusicListLyricsRef
    suspend fun uploadSong(name: String, bytes: ByteArray): MusicListAssetRef
    suspend fun uploadImage(name: String, bytes: ByteArray): MusicListAssetRef
    suspend fun createAssetLink(aId: Long, bId: Long): MusicListAssetLinkRef
    suspend fun createLyrics(lyrics: String): MusicListLyricsRef
    suspend fun extractGenre(id: Long): String
    suspend fun extractImage(id: Long): ByteArray
    suspend fun extractLyrics(id: Long): String
}

fun createRealMusicService(kv: KvService, http: HttpService): MusicService = RealMusicService(kv, http)

class RealMusicService(
    private val kv: KvService,
    private val http: HttpService,
    private val log: LogService = createRealLogService("RealMusicService"),
    private val url: String = "${kv.apiUrl}/api/music",
) : MusicService {

    override suspend fun listAsset(): MusicListAssetRef {
        val response = http.client.get("$url/list-asset")
        if (!response.status.isSuccess()) {
            log.e { "[listAsset] ${response.status}" }
            error("[listAsset] ${response.status}")
        }
        return MusicListAssetRef(response.readRawBytes())
    }

    override suspend fun listAssetLink(): MusicListAssetLinkRef {
        val response = http.client.get("$url/list-asset-link")
        if (!response.status.isSuccess()) {
            log.e { "[listAssetLink] ${response.status}" }
            error("[listAssetLink] ${response.status}")
        }
        return MusicListAssetLinkRef(response.readRawBytes())
    }

    override suspend fun listLyrics(): MusicListLyricsRef {
        val response = http.client.get("$url/list-lyrics")
        if (!response.status.isSuccess()) {
            log.e { "[listLyrics] ${response.status}" }
            error("[listLyrics] ${response.status}")
        }
        return MusicListLyricsRef(response.readRawBytes())
    }

    override suspend fun uploadSong(name: String, bytes: ByteArray): MusicListAssetRef {
        val response = http.client.submitFormWithBinaryData(
            url = "$url/upload-song",
            formData = formData {
                append(
                    "file",
                    InputProvider(bytes.size.toLong()) { ByteReadPacket(bytes) },
                    Headers.build { append(HttpHeaders.ContentDisposition, "filename=\"$name\"") },
                )
            },
        )
        if (!response.status.isSuccess()) {
            log.e { "[uploadSong] ${response.status}" }
            error("[uploadSong] ${response.status}")
        }
        return MusicListAssetRef(response.readRawBytes())
    }

    override suspend fun uploadImage(name: String, bytes: ByteArray): MusicListAssetRef {
        val response = http.client.submitFormWithBinaryData(
            url = "$url/upload-image",
            formData = formData {
                append(
                    "file",
                    InputProvider(bytes.size.toLong()) { ByteReadPacket(bytes) },
                    Headers.build { append(HttpHeaders.ContentDisposition, "filename=\"$name\"") },
                )
            },
        )
        if (!response.status.isSuccess()) {
            log.e { "[uploadImage] ${response.status}" }
            error("[uploadImage] ${response.status}")
        }
        return MusicListAssetRef(response.readRawBytes())
    }

    override suspend fun createAssetLink(aId: Long, bId: Long): MusicListAssetLinkRef {
        val response = http.client.post("$url/create-asset-link") {
            contentType(ContentType.Application.OctetStream)
            setBody(MusicCreateAssetLinkRef().apply { populate(aId, bId) }.bytes)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createAssetLink] ${response.status}" }
            error("[createAssetLink] ${response.status}")
        }
        return MusicListAssetLinkRef(response.readRawBytes())
    }

    override suspend fun createLyrics(lyrics: String): MusicListLyricsRef {
        val response = http.client.post("$url/create-lyrics") {
            contentType(ContentType.Application.OctetStream)
            setBody(MusicCreateLyricsRef().apply { populate(lyrics) }.bytes)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createLyrics] ${response.status}" }
            error("[createLyrics] ${response.status}")
        }
        return MusicListLyricsRef(response.readRawBytes())
    }

    override suspend fun extractGenre(id: Long): String {
        val response = http.client.post("$url/extract-genre") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(8).apply { writeLongLe(0, id) })
        }
        if (!response.status.isSuccess()) {
            log.e { "[extractGenre] ${response.status}" }
            error("[extractGenre] ${response.status}")
        }
        return response.readRawBytes().decodeToString()
    }

    override suspend fun extractImage(id: Long): ByteArray {
        val response = http.client.post("$url/extract-image") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(8).apply { writeLongLe(0, id) })
        }
        if (!response.status.isSuccess()) {
            log.e { "[extractImage] ${response.status}" }
            error("[extractImage] ${response.status}")
        }
        return response.readRawBytes()
    }

    override suspend fun extractLyrics(id: Long): String {
        val response = http.client.post("$url/extract-lyrics") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(8).apply { writeLongLe(0, id) })
        }
        if (!response.status.isSuccess()) {
            log.e { "[extractLyrics] ${response.status}" }
            error("[extractLyrics] ${response.status}")
        }
        return response.readRawBytes().decodeToString()
    }
}
