//package market.femi.services
//
//import io.ktor.client.request.get
//import io.ktor.client.request.header
//import io.ktor.client.request.patch
//import io.ktor.client.request.post
//import io.ktor.client.request.put
//import io.ktor.client.request.setBody
//import io.ktor.client.statement.bodyAsText
//import io.ktor.client.statement.readRawBytes
//import io.ktor.http.ContentType
//import io.ktor.http.contentType
//import io.ktor.http.isSuccess
//import market.femi.models.MusicListAnnotationRef
//import market.femi.models.MusicListGenreRef
//import market.femi.models.MusicListLineRef
//import market.femi.models.MusicListPartRef
//import market.femi.models.writeLongLe
//import market.femi.models.writeText
//
//interface MusicService {
//    object ListLine {
//        const val OPS_ID_EQ: ULong = 0x1uL
//        const val OPS_ID_GT: ULong = 0x2uL
//        const val OPS_ID_GTE: ULong = 0x3uL
//        const val OPS_ID_LT: ULong = 0x4uL
//        const val OPS_ID_LTE: ULong = 0x5uL
//        const val OPS_ASSET_ID_EQ: ULong = 0x8uL
//        const val OPS_ASSET_ID_GT: ULong = 0x10uL
//        const val OPS_ASSET_ID_GTE: ULong = 0x18uL
//        const val OPS_ASSET_ID_LT: ULong = 0x20uL
//        const val OPS_ASSET_ID_LTE: ULong = 0x28uL
//    }
//    suspend fun listLine(
//        namespace: String,
//        id: Long = 0,
//        assetId: Long = 0,
//        ops: ULong = 0uL,
//    ): MusicListLineRef
//    suspend fun createListLine(
//        namespace: String,
//        assetId: Long,
//    ): MusicListLineRef
//    suspend fun updateListLine(
//        namespace: String,
//        id: Long,
//        assetId: Long,
//    )
//    suspend fun patchListLineAssetId(
//        namespace: String,
//        id: Long,
//        assetId: Long,
//    )
//    object ListPart {
//        const val OPS_ID_EQ: ULong = 0x1uL
//        const val OPS_ID_GT: ULong = 0x2uL
//        const val OPS_ID_GTE: ULong = 0x3uL
//        const val OPS_ID_LT: ULong = 0x4uL
//        const val OPS_ID_LTE: ULong = 0x5uL
//        const val OPS_LINE_ID_EQ: ULong = 0x8uL
//        const val OPS_LINE_ID_GT: ULong = 0x10uL
//        const val OPS_LINE_ID_GTE: ULong = 0x18uL
//        const val OPS_LINE_ID_LT: ULong = 0x20uL
//        const val OPS_LINE_ID_LTE: ULong = 0x28uL
//        const val OPS_WORD_ID_EQ: ULong = 0x40uL
//        const val OPS_WORD_ID_GT: ULong = 0x80uL
//        const val OPS_WORD_ID_GTE: ULong = 0xC0uL
//        const val OPS_WORD_ID_LT: ULong = 0x100uL
//        const val OPS_WORD_ID_LTE: ULong = 0x140uL
//        const val OPS_SORT_EQ: ULong = 0x200uL
//        const val OPS_SORT_GT: ULong = 0x400uL
//        const val OPS_SORT_GTE: ULong = 0x600uL
//        const val OPS_SORT_LT: ULong = 0x800uL
//        const val OPS_SORT_LTE: ULong = 0xA00uL
//        const val OPS_START_EQ: ULong = 0x1000uL
//        const val OPS_START_GT: ULong = 0x2000uL
//        const val OPS_START_GTE: ULong = 0x3000uL
//        const val OPS_START_LT: ULong = 0x4000uL
//        const val OPS_START_LTE: ULong = 0x5000uL
//        const val OPS_END_EQ: ULong = 0x8000uL
//        const val OPS_END_GT: ULong = 0x10000uL
//        const val OPS_END_GTE: ULong = 0x18000uL
//        const val OPS_END_LT: ULong = 0x20000uL
//        const val OPS_END_LTE: ULong = 0x28000uL
//    }
//    suspend fun listPart(
//        namespace: String,
//        id: Long = 0,
//        lineId: Long = 0,
//        wordId: Long = 0,
//        sort: ULong = 0uL,
//        start: Double = 0.0,
//        end: Double = 0.0,
//        ops: ULong = 0uL,
//    ): MusicListPartRef
//    suspend fun createListPart(
//        namespace: String,
//        lineId: Long,
//        wordId: Long,
//        sort: ULong,
//        start: Double,
//        end: Double,
//    ): MusicListPartRef
//    suspend fun updateListPart(
//        namespace: String,
//        id: Long,
//        lineId: Long,
//        wordId: Long,
//        sort: ULong,
//        start: Double,
//        end: Double,
//    )
//    suspend fun patchListPartLineId(
//        namespace: String,
//        id: Long,
//        lineId: Long,
//    )
//    suspend fun patchListPartWordId(
//        namespace: String,
//        id: Long,
//        wordId: Long,
//    )
//    suspend fun patchListPartSort(
//        namespace: String,
//        id: Long,
//        sort: ULong,
//    )
//    suspend fun patchListPartStart(
//        namespace: String,
//        id: Long,
//        start: Double,
//    )
//    suspend fun patchListPartEnd(
//        namespace: String,
//        id: Long,
//        end: Double,
//    )
//    object ListAnnotation {
//        const val OPS_ID_EQ: ULong = 0x1uL
//        const val OPS_ID_GT: ULong = 0x2uL
//        const val OPS_ID_GTE: ULong = 0x3uL
//        const val OPS_ID_LT: ULong = 0x4uL
//        const val OPS_ID_LTE: ULong = 0x5uL
//        const val OPS_LINE_ID_EQ: ULong = 0x8uL
//        const val OPS_LINE_ID_GT: ULong = 0x10uL
//        const val OPS_LINE_ID_GTE: ULong = 0x18uL
//        const val OPS_LINE_ID_LT: ULong = 0x20uL
//        const val OPS_LINE_ID_LTE: ULong = 0x28uL
//        const val OPS_ANNOTATION_TYPE_EQ: ULong = 0x40uL
//        const val OPS_ANNOTATION_TYPE_GT: ULong = 0x80uL
//        const val OPS_ANNOTATION_TYPE_GTE: ULong = 0xC0uL
//        const val OPS_ANNOTATION_TYPE_LT: ULong = 0x100uL
//        const val OPS_ANNOTATION_TYPE_LTE: ULong = 0x140uL
//        const val OPS_VALUE_EQ: ULong = 0x200uL
//        const val OPS_VALUE_STARTS_WITH: ULong = 0xC00uL
//        const val OPS_VALUE_CONTAINS: ULong = 0xE00uL
//    }
//    suspend fun listAnnotation(
//        namespace: String,
//        id: Long = 0,
//        lineId: Long = 0,
//        annotationType: UByte = 0u,
//        value: String = "",
//        ops: ULong = 0uL,
//    ): MusicListAnnotationRef
//    suspend fun createListAnnotation(
//        namespace: String,
//        lineId: Long,
//        annotationType: UByte,
//        value: String,
//    ): MusicListAnnotationRef
//    suspend fun updateListAnnotation(
//        namespace: String,
//        id: Long,
//        lineId: Long,
//        annotationType: UByte,
//        value: String,
//    )
//    suspend fun patchListAnnotationLineId(
//        namespace: String,
//        id: Long,
//        lineId: Long,
//    )
//    suspend fun patchListAnnotationAnnotationType(
//        namespace: String,
//        id: Long,
//        annotationType: UByte,
//    )
//    suspend fun patchListAnnotationValue(
//        namespace: String,
//        id: Long,
//        value: String,
//    )
//    object ListGenre {
//        const val OPS_ID_EQ: ULong = 0x1uL
//        const val OPS_ID_GT: ULong = 0x2uL
//        const val OPS_ID_GTE: ULong = 0x3uL
//        const val OPS_ID_LT: ULong = 0x4uL
//        const val OPS_ID_LTE: ULong = 0x5uL
//        const val OPS_VALUE_EQ: ULong = 0x8uL
//        const val OPS_VALUE_STARTS_WITH: ULong = 0x30uL
//        const val OPS_VALUE_CONTAINS: ULong = 0x38uL
//    }
//    suspend fun listGenre(
//        namespace: String,
//        id: Long = 0,
//        value: String = "",
//        ops: ULong = 0uL,
//    ): MusicListGenreRef
//    suspend fun createListGenre(
//        namespace: String,
//        value: String,
//    ): MusicListGenreRef
//    suspend fun updateListGenre(
//        namespace: String,
//        id: Long,
//        value: String,
//    )
//    suspend fun patchListGenreValue(
//        namespace: String,
//        id: Long,
//        value: String,
//    )
//    suspend fun extractAsset(
//        namespace: String,
//        assetId: Long,
//        extractType: UByte,
//    ): ByteArray
//}
//
//fun createRealMusicService(kv: KvService, http: HttpService): MusicService = RealMusicService(kv, http)
//
//class RealMusicService(
//    private val kv: KvService,
//    private val http: HttpService,
//    private val logger: LoggerService = createRealLoggerService("RealMusicService"),
//    private val url: String = kv.apiUrl,
//) : MusicService {
//
//    override suspend fun listLine(
//        namespace: String,
//        id: Long,
//        assetId: Long,
//        ops: ULong,
//    ): MusicListLineRef {
//        val filter = ByteArray(64)
//        filter.writeLongLe(0, id)
//        filter.writeLongLe(16, assetId)
//        filter.writeLongLe(8, ops.toLong())
//        val response = http.client.get("$url/api/$namespace/music/list-line") {
//            header("filter", filter.toHexString())
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[listLine] ${response.status}: $reason" }
//            error("[listLine] ${response.status}: $reason")
//        }
//        return MusicListLineRef(response.readRawBytes())
//    }
//
//    override suspend fun createListLine(
//        namespace: String,
//        assetId: Long,
//    ): MusicListLineRef {
//        val body = ByteArray(64)
//        body.writeLongLe(16, assetId)
//        val response = http.client.post("$url/api/$namespace/music/list-line") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[createListLine] ${response.status}: $reason" }
//            error("[createListLine] ${response.status}: $reason")
//        }
//        return MusicListLineRef(response.readRawBytes())
//    }
//
//    override suspend fun updateListLine(
//        namespace: String,
//        id: Long,
//        assetId: Long,
//    ) {
//        val body = ByteArray(64)
//        body.writeLongLe(0, id)
//        body.writeLongLe(16, assetId)
//        val response = http.client.put("$url/api/$namespace/music/list-line") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[updateListLine] ${response.status}: $reason" }
//            error("[updateListLine] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListLineAssetId(
//        namespace: String,
//        id: Long,
//        assetId: Long,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, assetId)
//        val response = http.client.patch("$url/api/$namespace/music/list-line/asset-id") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListLineAssetId] ${response.status}: $reason" }
//            error("[patchListLineAssetId] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun listPart(
//        namespace: String,
//        id: Long,
//        lineId: Long,
//        wordId: Long,
//        sort: ULong,
//        start: Double,
//        end: Double,
//        ops: ULong,
//    ): MusicListPartRef {
//        val filter = ByteArray(64)
//        filter.writeLongLe(0, id)
//        filter.writeLongLe(16, lineId)
//        filter.writeLongLe(24, wordId)
//        filter.writeLongLe(32, sort.toLong())
//        filter.writeLongLe(40, start.toRawBits())
//        filter.writeLongLe(48, end.toRawBits())
//        filter.writeLongLe(8, ops.toLong())
//        val response = http.client.get("$url/api/$namespace/music/list-part") {
//            header("filter", filter.toHexString())
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[listPart] ${response.status}: $reason" }
//            error("[listPart] ${response.status}: $reason")
//        }
//        return MusicListPartRef(response.readRawBytes())
//    }
//
//    override suspend fun createListPart(
//        namespace: String,
//        lineId: Long,
//        wordId: Long,
//        sort: ULong,
//        start: Double,
//        end: Double,
//    ): MusicListPartRef {
//        val body = ByteArray(64)
//        body.writeLongLe(16, lineId)
//        body.writeLongLe(24, wordId)
//        body.writeLongLe(32, sort.toLong())
//        body.writeLongLe(40, start.toRawBits())
//        body.writeLongLe(48, end.toRawBits())
//        val response = http.client.post("$url/api/$namespace/music/list-part") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[createListPart] ${response.status}: $reason" }
//            error("[createListPart] ${response.status}: $reason")
//        }
//        return MusicListPartRef(response.readRawBytes())
//    }
//
//    override suspend fun updateListPart(
//        namespace: String,
//        id: Long,
//        lineId: Long,
//        wordId: Long,
//        sort: ULong,
//        start: Double,
//        end: Double,
//    ) {
//        val body = ByteArray(64)
//        body.writeLongLe(0, id)
//        body.writeLongLe(16, lineId)
//        body.writeLongLe(24, wordId)
//        body.writeLongLe(32, sort.toLong())
//        body.writeLongLe(40, start.toRawBits())
//        body.writeLongLe(48, end.toRawBits())
//        val response = http.client.put("$url/api/$namespace/music/list-part") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[updateListPart] ${response.status}: $reason" }
//            error("[updateListPart] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListPartLineId(
//        namespace: String,
//        id: Long,
//        lineId: Long,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, lineId)
//        val response = http.client.patch("$url/api/$namespace/music/list-part/line-id") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListPartLineId] ${response.status}: $reason" }
//            error("[patchListPartLineId] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListPartWordId(
//        namespace: String,
//        id: Long,
//        wordId: Long,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, wordId)
//        val response = http.client.patch("$url/api/$namespace/music/list-part/word-id") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListPartWordId] ${response.status}: $reason" }
//            error("[patchListPartWordId] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListPartSort(
//        namespace: String,
//        id: Long,
//        sort: ULong,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, sort.toLong())
//        val response = http.client.patch("$url/api/$namespace/music/list-part/sort") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListPartSort] ${response.status}: $reason" }
//            error("[patchListPartSort] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListPartStart(
//        namespace: String,
//        id: Long,
//        start: Double,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, start.toRawBits())
//        val response = http.client.patch("$url/api/$namespace/music/list-part/start") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListPartStart] ${response.status}: $reason" }
//            error("[patchListPartStart] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListPartEnd(
//        namespace: String,
//        id: Long,
//        end: Double,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, end.toRawBits())
//        val response = http.client.patch("$url/api/$namespace/music/list-part/end") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListPartEnd] ${response.status}: $reason" }
//            error("[patchListPartEnd] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun listAnnotation(
//        namespace: String,
//        id: Long,
//        lineId: Long,
//        annotationType: UByte,
//        value: String,
//        ops: ULong,
//    ): MusicListAnnotationRef {
//        val filter = ByteArray(64)
//        filter.writeLongLe(0, id)
//        filter.writeLongLe(16, lineId)
//        filter[24] = annotationType.toByte()
//        filter.writeText(25, 39, value)
//        filter.writeLongLe(8, ops.toLong())
//        val response = http.client.get("$url/api/$namespace/music/list-annotation") {
//            header("filter", filter.toHexString())
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[listAnnotation] ${response.status}: $reason" }
//            error("[listAnnotation] ${response.status}: $reason")
//        }
//        return MusicListAnnotationRef(response.readRawBytes())
//    }
//
//    override suspend fun createListAnnotation(
//        namespace: String,
//        lineId: Long,
//        annotationType: UByte,
//        value: String,
//    ): MusicListAnnotationRef {
//        val body = ByteArray(64)
//        body.writeLongLe(16, lineId)
//        body[24] = annotationType.toByte()
//        body.writeText(25, 39, value)
//        val response = http.client.post("$url/api/$namespace/music/list-annotation") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[createListAnnotation] ${response.status}: $reason" }
//            error("[createListAnnotation] ${response.status}: $reason")
//        }
//        return MusicListAnnotationRef(response.readRawBytes())
//    }
//
//    override suspend fun updateListAnnotation(
//        namespace: String,
//        id: Long,
//        lineId: Long,
//        annotationType: UByte,
//        value: String,
//    ) {
//        val body = ByteArray(64)
//        body.writeLongLe(0, id)
//        body.writeLongLe(16, lineId)
//        body[24] = annotationType.toByte()
//        body.writeText(25, 39, value)
//        val response = http.client.put("$url/api/$namespace/music/list-annotation") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[updateListAnnotation] ${response.status}: $reason" }
//            error("[updateListAnnotation] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListAnnotationLineId(
//        namespace: String,
//        id: Long,
//        lineId: Long,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, lineId)
//        val response = http.client.patch("$url/api/$namespace/music/list-annotation/line-id") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListAnnotationLineId] ${response.status}: $reason" }
//            error("[patchListAnnotationLineId] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListAnnotationAnnotationType(
//        namespace: String,
//        id: Long,
//        annotationType: UByte,
//    ) {
//        val body = ByteArray(9)
//        body.writeLongLe(0, id)
//        body[8] = annotationType.toByte()
//        val response = http.client.patch("$url/api/$namespace/music/list-annotation/annotation-type") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListAnnotationAnnotationType] ${response.status}: $reason" }
//            error("[patchListAnnotationAnnotationType] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListAnnotationValue(
//        namespace: String,
//        id: Long,
//        value: String,
//    ) {
//        val body = ByteArray(47)
//        body.writeLongLe(0, id)
//        body.writeText(8, 39, value)
//        val response = http.client.patch("$url/api/$namespace/music/list-annotation/value") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListAnnotationValue] ${response.status}: $reason" }
//            error("[patchListAnnotationValue] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun listGenre(
//        namespace: String,
//        id: Long,
//        value: String,
//        ops: ULong,
//    ): MusicListGenreRef {
//        val filter = ByteArray(64)
//        filter.writeLongLe(0, id)
//        filter.writeText(16, 32, value)
//        filter.writeLongLe(8, ops.toLong())
//        val response = http.client.get("$url/api/$namespace/music/list-genre") {
//            header("filter", filter.toHexString())
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[listGenre] ${response.status}: $reason" }
//            error("[listGenre] ${response.status}: $reason")
//        }
//        return MusicListGenreRef(response.readRawBytes())
//    }
//
//    override suspend fun createListGenre(
//        namespace: String,
//        value: String,
//    ): MusicListGenreRef {
//        val body = ByteArray(64)
//        body.writeText(16, 32, value)
//        val response = http.client.post("$url/api/$namespace/music/list-genre") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[createListGenre] ${response.status}: $reason" }
//            error("[createListGenre] ${response.status}: $reason")
//        }
//        return MusicListGenreRef(response.readRawBytes())
//    }
//
//    override suspend fun updateListGenre(
//        namespace: String,
//        id: Long,
//        value: String,
//    ) {
//        val body = ByteArray(64)
//        body.writeLongLe(0, id)
//        body.writeText(16, 32, value)
//        val response = http.client.put("$url/api/$namespace/music/list-genre") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[updateListGenre] ${response.status}: $reason" }
//            error("[updateListGenre] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListGenreValue(
//        namespace: String,
//        id: Long,
//        value: String,
//    ) {
//        val body = ByteArray(40)
//        body.writeLongLe(0, id)
//        body.writeText(8, 32, value)
//        val response = http.client.patch("$url/api/$namespace/music/list-genre/value") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListGenreValue] ${response.status}: $reason" }
//            error("[patchListGenreValue] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun extractAsset(
//        namespace: String,
//        assetId: Long,
//        extractType: UByte,
//    ): ByteArray {
//        val body = ByteArray(64)
//        body.writeLongLe(0, assetId)
//        body[8] = extractType.toByte()
//        val response = http.client.post("$url/api/$namespace/music/extract-asset") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[extractAsset] ${response.status}: $reason" }
//            error("[extractAsset] ${response.status}: $reason")
//        }
//        return response.readRawBytes()
//    }
//}
//