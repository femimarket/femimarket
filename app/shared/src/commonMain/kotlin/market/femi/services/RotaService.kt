//package market.femi.services
//
//import io.ktor.client.request.post
//import io.ktor.client.request.setBody
//import io.ktor.client.statement.bodyAsText
//import io.ktor.http.ContentType
//import io.ktor.http.contentType
//import io.ktor.http.isSuccess
//import market.femi.models.writeLongLe
//
//interface RotaService {
//    suspend fun aiRules(
//        namespace: String,
//        postId: Long,
//    )
//    suspend fun generate(
//        namespace: String,
//        postId: Long,
//        recordsTextId: Long,
//        strictness: UByte,
//        favor: UByte,
//        lawless: UByte,
//        compute: UByte,
//    )
//}
//
//fun createRealRotaService(kv: KvService, http: HttpService): RotaService = RealRotaService(kv, http)
//
//class RealRotaService(
//    private val kv: KvService,
//    private val http: HttpService,
//    private val logger: LoggerService = createRealLoggerService("RealRotaService"),
//    private val url: String = kv.apiUrl,
//) : RotaService {
//
//    override suspend fun aiRules(
//        namespace: String,
//        postId: Long,
//    ) {
//        val body = ByteArray(64)
//        body.writeLongLe(0, postId)
//        val response = http.client.post("$url/api/$namespace/rota/ai-rules") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[aiRules] ${response.status}: $reason" }
//            error("[aiRules] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun generate(
//        namespace: String,
//        postId: Long,
//        recordsTextId: Long,
//        strictness: UByte,
//        favor: UByte,
//        lawless: UByte,
//        compute: UByte,
//    ) {
//        val body = ByteArray(64)
//        body.writeLongLe(0, postId)
//        body.writeLongLe(8, recordsTextId)
//        body[16] = strictness.toByte()
//        body[17] = favor.toByte()
//        body[18] = lawless.toByte()
//        body[19] = compute.toByte()
//        val response = http.client.post("$url/api/$namespace/rota/generate") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[generate] ${response.status}: $reason" }
//            error("[generate] ${response.status}: $reason")
//        }
//    }
//}
//