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
//import market.femi.models.PaymentListPaymentRef
//import market.femi.models.writeLongLe
//
//interface PaymentService {
//    object ListPayment {
//        const val OPS_ID_EQ: ULong = 0x1uL
//        const val OPS_ID_GT: ULong = 0x2uL
//        const val OPS_ID_GTE: ULong = 0x3uL
//        const val OPS_ID_LT: ULong = 0x4uL
//        const val OPS_ID_LTE: ULong = 0x5uL
//        const val OPS_USER_ID_EQ: ULong = 0x8uL
//        const val OPS_USER_ID_GT: ULong = 0x10uL
//        const val OPS_USER_ID_GTE: ULong = 0x18uL
//        const val OPS_USER_ID_LT: ULong = 0x20uL
//        const val OPS_USER_ID_LTE: ULong = 0x28uL
//        const val OPS_B_ID_EQ: ULong = 0x40uL
//        const val OPS_B_ID_GT: ULong = 0x80uL
//        const val OPS_B_ID_GTE: ULong = 0xC0uL
//        const val OPS_B_ID_LT: ULong = 0x100uL
//        const val OPS_B_ID_LTE: ULong = 0x140uL
//        const val OPS_PENCE_EQ: ULong = 0x200uL
//        const val OPS_PENCE_GT: ULong = 0x400uL
//        const val OPS_PENCE_GTE: ULong = 0x600uL
//        const val OPS_PENCE_LT: ULong = 0x800uL
//        const val OPS_PENCE_LTE: ULong = 0xA00uL
//        const val OPS_TIMESTAMP_EQ: ULong = 0x1000uL
//        const val OPS_TIMESTAMP_GT: ULong = 0x2000uL
//        const val OPS_TIMESTAMP_GTE: ULong = 0x3000uL
//        const val OPS_TIMESTAMP_LT: ULong = 0x4000uL
//        const val OPS_TIMESTAMP_LTE: ULong = 0x5000uL
//        const val OPS_UNTIL_EQ: ULong = 0x8000uL
//        const val OPS_UNTIL_GT: ULong = 0x10000uL
//        const val OPS_UNTIL_GTE: ULong = 0x18000uL
//        const val OPS_UNTIL_LT: ULong = 0x20000uL
//        const val OPS_UNTIL_LTE: ULong = 0x28000uL
//    }
//    suspend fun listPayment(
//        namespace: String,
//        id: Long = 0,
//        userId: Long = 0,
//        bId: Long = 0,
//        pence: ULong = 0uL,
//        timestamp: ULong = 0uL,
//        until: ULong = 0uL,
//        ops: ULong = 0uL,
//    ): PaymentListPaymentRef
//    suspend fun createListPayment(
//        namespace: String,
//        userId: Long,
//        bId: Long,
//        pence: ULong,
//        timestamp: ULong,
//        until: ULong,
//    ): PaymentListPaymentRef
//    suspend fun updateListPayment(
//        namespace: String,
//        id: Long,
//        userId: Long,
//        bId: Long,
//        pence: ULong,
//        timestamp: ULong,
//        until: ULong,
//    )
//    suspend fun patchListPaymentUserId(
//        namespace: String,
//        id: Long,
//        userId: Long,
//    )
//    suspend fun patchListPaymentBId(
//        namespace: String,
//        id: Long,
//        bId: Long,
//    )
//    suspend fun patchListPaymentPence(
//        namespace: String,
//        id: Long,
//        pence: ULong,
//    )
//    suspend fun patchListPaymentTimestamp(
//        namespace: String,
//        id: Long,
//        timestamp: ULong,
//    )
//    suspend fun patchListPaymentUntil(
//        namespace: String,
//        id: Long,
//        until: ULong,
//    )
//}
//
//fun createRealPaymentService(kv: KvService, http: HttpService): PaymentService = RealPaymentService(kv, http)
//
//class RealPaymentService(
//    private val kv: KvService,
//    private val http: HttpService,
//    private val logger: LoggerService = createRealLoggerService("RealPaymentService"),
//    private val url: String = kv.apiUrl,
//) : PaymentService {
//
//    override suspend fun listPayment(
//        namespace: String,
//        id: Long,
//        userId: Long,
//        bId: Long,
//        pence: ULong,
//        timestamp: ULong,
//        until: ULong,
//        ops: ULong,
//    ): PaymentListPaymentRef {
//        val filter = ByteArray(64)
//        filter.writeLongLe(0, id)
//        filter.writeLongLe(16, userId)
//        filter.writeLongLe(24, bId)
//        filter.writeLongLe(32, pence.toLong())
//        filter.writeLongLe(40, timestamp.toLong())
//        filter.writeLongLe(48, until.toLong())
//        filter.writeLongLe(8, ops.toLong())
//        val response = http.client.get("$url/api/$namespace/payment/list-payment") {
//            header("filter", filter.toHexString())
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[listPayment] ${response.status}: $reason" }
//            error("[listPayment] ${response.status}: $reason")
//        }
//        return PaymentListPaymentRef(response.readRawBytes())
//    }
//
//    override suspend fun createListPayment(
//        namespace: String,
//        userId: Long,
//        bId: Long,
//        pence: ULong,
//        timestamp: ULong,
//        until: ULong,
//    ): PaymentListPaymentRef {
//        val body = ByteArray(64)
//        body.writeLongLe(16, userId)
//        body.writeLongLe(24, bId)
//        body.writeLongLe(32, pence.toLong())
//        body.writeLongLe(40, timestamp.toLong())
//        body.writeLongLe(48, until.toLong())
//        val response = http.client.post("$url/api/$namespace/payment/list-payment") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[createListPayment] ${response.status}: $reason" }
//            error("[createListPayment] ${response.status}: $reason")
//        }
//        return PaymentListPaymentRef(response.readRawBytes())
//    }
//
//    override suspend fun updateListPayment(
//        namespace: String,
//        id: Long,
//        userId: Long,
//        bId: Long,
//        pence: ULong,
//        timestamp: ULong,
//        until: ULong,
//    ) {
//        val body = ByteArray(64)
//        body.writeLongLe(0, id)
//        body.writeLongLe(16, userId)
//        body.writeLongLe(24, bId)
//        body.writeLongLe(32, pence.toLong())
//        body.writeLongLe(40, timestamp.toLong())
//        body.writeLongLe(48, until.toLong())
//        val response = http.client.put("$url/api/$namespace/payment/list-payment") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[updateListPayment] ${response.status}: $reason" }
//            error("[updateListPayment] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListPaymentUserId(
//        namespace: String,
//        id: Long,
//        userId: Long,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, userId)
//        val response = http.client.patch("$url/api/$namespace/payment/list-payment/user-id") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListPaymentUserId] ${response.status}: $reason" }
//            error("[patchListPaymentUserId] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListPaymentBId(
//        namespace: String,
//        id: Long,
//        bId: Long,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, bId)
//        val response = http.client.patch("$url/api/$namespace/payment/list-payment/b-id") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListPaymentBId] ${response.status}: $reason" }
//            error("[patchListPaymentBId] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListPaymentPence(
//        namespace: String,
//        id: Long,
//        pence: ULong,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, pence.toLong())
//        val response = http.client.patch("$url/api/$namespace/payment/list-payment/pence") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListPaymentPence] ${response.status}: $reason" }
//            error("[patchListPaymentPence] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListPaymentTimestamp(
//        namespace: String,
//        id: Long,
//        timestamp: ULong,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, timestamp.toLong())
//        val response = http.client.patch("$url/api/$namespace/payment/list-payment/timestamp") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListPaymentTimestamp] ${response.status}: $reason" }
//            error("[patchListPaymentTimestamp] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListPaymentUntil(
//        namespace: String,
//        id: Long,
//        until: ULong,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, until.toLong())
//        val response = http.client.patch("$url/api/$namespace/payment/list-payment/until") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListPaymentUntil] ${response.status}: $reason" }
//            error("[patchListPaymentUntil] ${response.status}: $reason")
//        }
//    }
//}
//