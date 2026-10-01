package market.femi.services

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
import market.femi.models.MusicListAnnotationRef
import market.femi.models.MusicListGenreRef
import market.femi.models.MusicListLineRef
import market.femi.models.MusicListPartRef
import market.femi.models.writeLongLe
import market.femi.models.writeText

interface MusicService {
    object ListLine {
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
    }
    suspend fun listLine(
        id: Long = 0,
        assetId: Long = 0,
        ops: ULong = 0uL,
    ): MusicListLineRef
    suspend fun createListLine(
        assetId: Long,
    ): MusicListLineRef
    suspend fun updateListLine(
        id: Long,
        assetId: Long,
    )
    suspend fun patchListLineAssetId(
        id: Long,
        assetId: Long,
    )
    object ListPart {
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
        const val OPS_WORD_ID_EQ: ULong = 0x40uL
        const val OPS_WORD_ID_GT: ULong = 0x80uL
        const val OPS_WORD_ID_GTE: ULong = 0xC0uL
        const val OPS_WORD_ID_LT: ULong = 0x100uL
        const val OPS_WORD_ID_LTE: ULong = 0x140uL
        const val OPS_SORT_EQ: ULong = 0x200uL
        const val OPS_SORT_GT: ULong = 0x400uL
        const val OPS_SORT_GTE: ULong = 0x600uL
        const val OPS_SORT_LT: ULong = 0x800uL
        const val OPS_SORT_LTE: ULong = 0xA00uL
        const val OPS_START_EQ: ULong = 0x1000uL
        const val OPS_START_GT: ULong = 0x2000uL
        const val OPS_START_GTE: ULong = 0x3000uL
        const val OPS_START_LT: ULong = 0x4000uL
        const val OPS_START_LTE: ULong = 0x5000uL
        const val OPS_END_EQ: ULong = 0x8000uL
        const val OPS_END_GT: ULong = 0x10000uL
        const val OPS_END_GTE: ULong = 0x18000uL
        const val OPS_END_LT: ULong = 0x20000uL
        const val OPS_END_LTE: ULong = 0x28000uL
    }
    suspend fun listPart(
        id: Long = 0,
        lineId: Long = 0,
        wordId: Long = 0,
        sort: ULong = 0uL,
        start: Double = 0.0,
        end: Double = 0.0,
        ops: ULong = 0uL,
    ): MusicListPartRef
    suspend fun createListPart(
        lineId: Long,
        wordId: Long,
        sort: ULong,
        start: Double,
        end: Double,
    ): MusicListPartRef
    suspend fun updateListPart(
        id: Long,
        lineId: Long,
        wordId: Long,
        sort: ULong,
        start: Double,
        end: Double,
    )
    suspend fun patchListPartLineId(
        id: Long,
        lineId: Long,
    )
    suspend fun patchListPartWordId(
        id: Long,
        wordId: Long,
    )
    suspend fun patchListPartSort(
        id: Long,
        sort: ULong,
    )
    suspend fun patchListPartStart(
        id: Long,
        start: Double,
    )
    suspend fun patchListPartEnd(
        id: Long,
        end: Double,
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
    suspend fun extractAsset(
        assetId: Long,
        extractType: UByte,
    ): ByteArray
}

fun createRealMusicService(kv: KvService, http: HttpService): MusicService = RealMusicService(kv, http)

class RealMusicService(
    private val kv: KvService,
    private val http: HttpService,
    private val log: LogService = createRealLogService("RealMusicService"),
    private val url: String = "${kv.apiUrl}/api/music",
) : MusicService {

    override suspend fun listLine(
        id: Long,
        assetId: Long,
        ops: ULong,
    ): MusicListLineRef {
        val filter = ByteArray(64)
        filter.writeLongLe(0, id)
        filter.writeLongLe(16, assetId)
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
        assetId: Long,
    ): MusicListLineRef {
        val body = ByteArray(64)
        body.writeLongLe(16, assetId)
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
        assetId: Long,
    ) {
        val body = ByteArray(64)
        body.writeLongLe(0, id)
        body.writeLongLe(16, assetId)
        val response = http.client.put("$url/list-line") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListLine] ${response.status}" }
            error("[updateListLine] ${response.status}")
        }
    }

    override suspend fun patchListLineAssetId(
        id: Long,
        assetId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, assetId)
        val response = http.client.patch("$url/list-line/asset-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListLineAssetId] ${response.status}" }
            error("[patchListLineAssetId] ${response.status}")
        }
    }

    override suspend fun listPart(
        id: Long,
        lineId: Long,
        wordId: Long,
        sort: ULong,
        start: Double,
        end: Double,
        ops: ULong,
    ): MusicListPartRef {
        val filter = ByteArray(64)
        filter.writeLongLe(0, id)
        filter.writeLongLe(16, lineId)
        filter.writeLongLe(24, wordId)
        filter.writeLongLe(32, sort.toLong())
        filter.writeLongLe(40, start.toRawBits())
        filter.writeLongLe(48, end.toRawBits())
        filter.writeLongLe(8, ops.toLong())
        val response = http.client.get("$url/list-part") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            log.e { "[listPart] ${response.status}" }
            error("[listPart] ${response.status}")
        }
        return MusicListPartRef(response.readRawBytes())
    }

    override suspend fun createListPart(
        lineId: Long,
        wordId: Long,
        sort: ULong,
        start: Double,
        end: Double,
    ): MusicListPartRef {
        val body = ByteArray(64)
        body.writeLongLe(16, lineId)
        body.writeLongLe(24, wordId)
        body.writeLongLe(32, sort.toLong())
        body.writeLongLe(40, start.toRawBits())
        body.writeLongLe(48, end.toRawBits())
        val response = http.client.post("$url/list-part") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListPart] ${response.status}" }
            error("[createListPart] ${response.status}")
        }
        return MusicListPartRef(response.readRawBytes())
    }

    override suspend fun updateListPart(
        id: Long,
        lineId: Long,
        wordId: Long,
        sort: ULong,
        start: Double,
        end: Double,
    ) {
        val body = ByteArray(64)
        body.writeLongLe(0, id)
        body.writeLongLe(16, lineId)
        body.writeLongLe(24, wordId)
        body.writeLongLe(32, sort.toLong())
        body.writeLongLe(40, start.toRawBits())
        body.writeLongLe(48, end.toRawBits())
        val response = http.client.put("$url/list-part") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListPart] ${response.status}" }
            error("[updateListPart] ${response.status}")
        }
    }

    override suspend fun patchListPartLineId(
        id: Long,
        lineId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, lineId)
        val response = http.client.patch("$url/list-part/line-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListPartLineId] ${response.status}" }
            error("[patchListPartLineId] ${response.status}")
        }
    }

    override suspend fun patchListPartWordId(
        id: Long,
        wordId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, wordId)
        val response = http.client.patch("$url/list-part/word-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListPartWordId] ${response.status}" }
            error("[patchListPartWordId] ${response.status}")
        }
    }

    override suspend fun patchListPartSort(
        id: Long,
        sort: ULong,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, sort.toLong())
        val response = http.client.patch("$url/list-part/sort") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListPartSort] ${response.status}" }
            error("[patchListPartSort] ${response.status}")
        }
    }

    override suspend fun patchListPartStart(
        id: Long,
        start: Double,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, start.toRawBits())
        val response = http.client.patch("$url/list-part/start") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListPartStart] ${response.status}" }
            error("[patchListPartStart] ${response.status}")
        }
    }

    override suspend fun patchListPartEnd(
        id: Long,
        end: Double,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, end.toRawBits())
        val response = http.client.patch("$url/list-part/end") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListPartEnd] ${response.status}" }
            error("[patchListPartEnd] ${response.status}")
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

    override suspend fun extractAsset(
        assetId: Long,
        extractType: UByte,
    ): ByteArray {
        val body = ByteArray(64)
        body.writeLongLe(0, assetId)
        body[8] = extractType.toByte()
        val response = http.client.post("$url/extract-asset") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[extractAsset] ${response.status}" }
            error("[extractAsset] ${response.status}")
        }
        return response.readRawBytes()
    }
}
