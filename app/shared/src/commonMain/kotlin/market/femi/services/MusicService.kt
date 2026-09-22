package market.femi.services

import io.ktor.client.request.forms.FormPart
import io.ktor.client.request.forms.InputProvider
import io.ktor.client.statement.readRawBytes
import io.ktor.http.Headers
import io.ktor.http.HttpHeaders
import io.ktor.utils.io.core.ByteReadPacket
import market.femi.music.apis.AssetsApi
import market.femi.music.apis.LyricsApi
import market.femi.music.models.Asset
import market.femi.music.models.Lyrics
import market.femi.music.models.LyricsCreate

interface MusicService {
    suspend fun songUpload(name: String, bytes: ByteArray): Asset
    suspend fun songExtractImage(id: Long): ByteArray
    suspend fun songExtractLyrics(id: Long): String
    suspend fun songExtractGenre(id: Long): String
    suspend fun image(name: String, bytes: ByteArray): Asset
    suspend fun lyrics(lyrics: String): Lyrics
}

fun createRealMusicService(kv: KvService, http: HttpService): MusicService = RealOpenApiMusicService(kv, http)

class RealOpenApiMusicService(
    private val kv: KvService,
    private val http: HttpService,
    private val log: LogService = createRealLogService("RealOpenApiMusicService"),
    private val url: String = "${kv.apiUrl}/api/music",
) : MusicService {

    private val api = AssetsApi(url, http.client)

    override suspend fun songUpload(name: String, bytes: ByteArray): Asset {
        // the generated client leaves the multipart plumbing to the caller: the
        // Content-Disposition filename is REQUIRED — the server 400s without it.
        val response = api.upload(
            FormPart(
                "file",
                InputProvider(bytes.size.toLong()) { ByteReadPacket(bytes) },
                Headers.build {
                    append(HttpHeaders.ContentDisposition, "form-data; name=\"file\"; filename=\"$name\"")
                },
            )
        )
        if (!response.success) {
            log.e { "[songUpload] ${response.status}" }
            error("[songUpload] ${response.status}")
        }
        return response.body()
    }

    override suspend fun songExtractImage(id: Long): ByteArray {
        val response = api.extractImage(id)
        if (!response.success) {
            log.e { "[songExtractImage] ${response.status}" }
            error("[songExtractImage] ${response.status}")
        }
        return response.response.readRawBytes()
    }

    override suspend fun songExtractLyrics(id: Long): String {
        val response = api.extractLyrics(id)
        if (!response.success) {
            log.e { "[songExtractLyrics] ${response.status}" }
            error("[songExtractLyrics] ${response.status}")
        }
        return response.body()
    }

    override suspend fun songExtractGenre(id: Long): String {
        val response = api.extractGenre(id)
        if (!response.success) {
            log.e { "[songExtractGenre] ${response.status}" }
            error("[songExtractGenre] ${response.status}")
        }
        return response.body()
    }

    override suspend fun image(name: String, bytes: ByteArray): Asset {
        val response = api.uploadImage(
            FormPart(
                "file",
                InputProvider(bytes.size.toLong()) { ByteReadPacket(bytes) },
                Headers.build {
                    append(HttpHeaders.ContentDisposition, "form-data; name=\"file\"; filename=\"$name\"")
                },
            )
        )
        if (!response.success) {
            log.e { "[image] ${response.status}" }
            error("[image] ${response.status}")
        }
        return response.body()
    }

    override suspend fun lyrics(lyrics: String): Lyrics {
        val response = LyricsApi(url, http.client).create(LyricsCreate(lyrics = lyrics))
        if (!response.success) {
            log.e { "[lyrics] ${response.status}" }
            error("[lyrics] ${response.status}")
        }
        return response.body()
    }
}
