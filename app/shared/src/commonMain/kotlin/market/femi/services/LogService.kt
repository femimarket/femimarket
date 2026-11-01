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
//import market.femi.models.LogListLogRef
//import market.femi.models.writeLongLe
//import market.femi.models.writeText
//
//interface LogService {
//    object ListLog {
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
//        const val OPS_PASSWORD_EQ: ULong = 0x40uL
//        const val OPS_PASSWORD_STARTS_WITH: ULong = 0x180uL
//        const val OPS_PASSWORD_CONTAINS: ULong = 0x1C0uL
//        const val OPS_TIMESTAMP_EQ: ULong = 0x200uL
//        const val OPS_TIMESTAMP_GT: ULong = 0x400uL
//        const val OPS_TIMESTAMP_GTE: ULong = 0x600uL
//        const val OPS_TIMESTAMP_LT: ULong = 0x800uL
//        const val OPS_TIMESTAMP_LTE: ULong = 0xA00uL
//    }
//    suspend fun listLog(
//        namespace: String,
//        id: Long = 0,
//        assetId: Long = 0,
//        password: String = "",
//        timestamp: Long = 0,
//        ops: ULong = 0uL,
//    ): LogListLogRef
//    suspend fun createListLog(
//        namespace: String,
//        assetId: Long,
//        password: String,
//        timestamp: Long,
//    ): LogListLogRef
//    suspend fun updateListLog(
//        namespace: String,
//        id: Long,
//        assetId: Long,
//        password: String,
//        timestamp: Long,
//    )
//    suspend fun patchListLogAssetId(
//        namespace: String,
//        id: Long,
//        assetId: Long,
//    )
//    suspend fun patchListLogPassword(
//        namespace: String,
//        id: Long,
//        password: String,
//    )
//    suspend fun patchListLogTimestamp(
//        namespace: String,
//        id: Long,
//        timestamp: Long,
//    )
//    suspend fun readEntry(
//        namespace: String,
//        logId: Long,
//        skip: ULong,
//        count: ULong,
//    ): ByteArray
//}
//
//fun createRealLogService(kv: KvService, http: HttpService): LogService = RealLogService(kv, http)
//
//class RealLogService(
//    private val kv: KvService,
//    private val http: HttpService,
//    private val logger: LoggerService = createRealLoggerService("RealLogService"),
//    private val url: String = kv.apiUrl,
//) : LogService {
//
//    override suspend fun listLog(
//        namespace: String,
//        id: Long,
//        assetId: Long,
//        password: String,
//        timestamp: Long,
//        ops: ULong,
//    ): LogListLogRef {
//        val filter = ByteArray(64)
//        filter.writeLongLe(0, id)
//        filter.writeLongLe(16, assetId)
//        filter.writeText(24, 32, password)
//        filter.writeLongLe(56, timestamp)
//        filter.writeLongLe(8, ops.toLong())
//        val response = http.client.get("$url/api/$namespace/log/list-log") {
//            header("filter", filter.toHexString())
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[listLog] ${response.status}: $reason" }
//            error("[listLog] ${response.status}: $reason")
//        }
//        return LogListLogRef(response.readRawBytes())
//    }
//
//    override suspend fun createListLog(
//        namespace: String,
//        assetId: Long,
//        password: String,
//        timestamp: Long,
//    ): LogListLogRef {
//        val body = ByteArray(64)
//        body.writeLongLe(16, assetId)
//        body.writeText(24, 32, password)
//        body.writeLongLe(56, timestamp)
//        val response = http.client.post("$url/api/$namespace/log/list-log") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[createListLog] ${response.status}: $reason" }
//            error("[createListLog] ${response.status}: $reason")
//        }
//        return LogListLogRef(response.readRawBytes())
//    }
//
//    override suspend fun updateListLog(
//        namespace: String,
//        id: Long,
//        assetId: Long,
//        password: String,
//        timestamp: Long,
//    ) {
//        val body = ByteArray(64)
//        body.writeLongLe(0, id)
//        body.writeLongLe(16, assetId)
//        body.writeText(24, 32, password)
//        body.writeLongLe(56, timestamp)
//        val response = http.client.put("$url/api/$namespace/log/list-log") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[updateListLog] ${response.status}: $reason" }
//            error("[updateListLog] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListLogAssetId(
//        namespace: String,
//        id: Long,
//        assetId: Long,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, assetId)
//        val response = http.client.patch("$url/api/$namespace/log/list-log/asset-id") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListLogAssetId] ${response.status}: $reason" }
//            error("[patchListLogAssetId] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListLogPassword(
//        namespace: String,
//        id: Long,
//        password: String,
//    ) {
//        val body = ByteArray(40)
//        body.writeLongLe(0, id)
//        body.writeText(8, 32, password)
//        val response = http.client.patch("$url/api/$namespace/log/list-log/password") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListLogPassword] ${response.status}: $reason" }
//            error("[patchListLogPassword] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListLogTimestamp(
//        namespace: String,
//        id: Long,
//        timestamp: Long,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, timestamp)
//        val response = http.client.patch("$url/api/$namespace/log/list-log/timestamp") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListLogTimestamp] ${response.status}: $reason" }
//            error("[patchListLogTimestamp] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun readEntry(
//        namespace: String,
//        logId: Long,
//        skip: ULong,
//        count: ULong,
//    ): ByteArray {
//        val body = ByteArray(64)
//        body.writeLongLe(0, logId)
//        body.writeLongLe(8, skip.toLong())
//        body.writeLongLe(16, count.toLong())
//        val response = http.client.post("$url/api/$namespace/log/read-entry") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[readEntry] ${response.status}: $reason" }
//            error("[readEntry] ${response.status}: $reason")
//        }
//        return response.readRawBytes()
//    }
//}
//