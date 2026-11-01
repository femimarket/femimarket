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
//import market.femi.models.GraphListGroupRef
//import market.femi.models.GraphListLinkRef
//import market.femi.models.writeLongLe
//import market.femi.models.writeText
//
//interface GraphService {
//    object ListLink {
//        const val OPS_ID_EQ: ULong = 0x1uL
//        const val OPS_ID_GT: ULong = 0x2uL
//        const val OPS_ID_GTE: ULong = 0x3uL
//        const val OPS_ID_LT: ULong = 0x4uL
//        const val OPS_ID_LTE: ULong = 0x5uL
//        const val OPS_A_ID_EQ: ULong = 0x8uL
//        const val OPS_A_ID_GT: ULong = 0x10uL
//        const val OPS_A_ID_GTE: ULong = 0x18uL
//        const val OPS_A_ID_LT: ULong = 0x20uL
//        const val OPS_A_ID_LTE: ULong = 0x28uL
//        const val OPS_B_ID_EQ: ULong = 0x40uL
//        const val OPS_B_ID_GT: ULong = 0x80uL
//        const val OPS_B_ID_GTE: ULong = 0xC0uL
//        const val OPS_B_ID_LT: ULong = 0x100uL
//        const val OPS_B_ID_LTE: ULong = 0x140uL
//        const val OPS_LINK_TYPE_EQ: ULong = 0x200uL
//        const val OPS_LINK_TYPE_GT: ULong = 0x400uL
//        const val OPS_LINK_TYPE_GTE: ULong = 0x600uL
//        const val OPS_LINK_TYPE_LT: ULong = 0x800uL
//        const val OPS_LINK_TYPE_LTE: ULong = 0xA00uL
//    }
//    suspend fun listLink(
//        namespace: String,
//        id: Long = 0,
//        aId: Long = 0,
//        bId: Long = 0,
//        linkType: UByte = 0u,
//        ops: ULong = 0uL,
//    ): GraphListLinkRef
//    suspend fun createListLink(
//        namespace: String,
//        aId: Long,
//        bId: Long,
//        linkType: UByte,
//    ): GraphListLinkRef
//    suspend fun updateListLink(
//        namespace: String,
//        id: Long,
//        aId: Long,
//        bId: Long,
//        linkType: UByte,
//    )
//    suspend fun patchListLinkAId(
//        namespace: String,
//        id: Long,
//        aId: Long,
//    )
//    suspend fun patchListLinkBId(
//        namespace: String,
//        id: Long,
//        bId: Long,
//    )
//    suspend fun patchListLinkLinkType(
//        namespace: String,
//        id: Long,
//        linkType: UByte,
//    )
//    object ListGroup {
//        const val OPS_ID_EQ: ULong = 0x1uL
//        const val OPS_ID_GT: ULong = 0x2uL
//        const val OPS_ID_GTE: ULong = 0x3uL
//        const val OPS_ID_LT: ULong = 0x4uL
//        const val OPS_ID_LTE: ULong = 0x5uL
//        const val OPS_NAME_EQ: ULong = 0x8uL
//        const val OPS_NAME_STARTS_WITH: ULong = 0x30uL
//        const val OPS_NAME_CONTAINS: ULong = 0x38uL
//    }
//    suspend fun listGroup(
//        namespace: String,
//        id: Long = 0,
//        name: String = "",
//        ops: ULong = 0uL,
//    ): GraphListGroupRef
//    suspend fun createListGroup(
//        namespace: String,
//        name: String,
//    ): GraphListGroupRef
//    suspend fun updateListGroup(
//        namespace: String,
//        id: Long,
//        name: String,
//    )
//    suspend fun patchListGroupName(
//        namespace: String,
//        id: Long,
//        name: String,
//    )
//}
//
//fun createRealGraphService(kv: KvService, http: HttpService): GraphService = RealGraphService(kv, http)
//
//class RealGraphService(
//    private val kv: KvService,
//    private val http: HttpService,
//    private val logger: LoggerService = createRealLoggerService("RealGraphService"),
//    private val url: String = kv.apiUrl,
//) : GraphService {
//
//    override suspend fun listLink(
//        namespace: String,
//        id: Long,
//        aId: Long,
//        bId: Long,
//        linkType: UByte,
//        ops: ULong,
//    ): GraphListLinkRef {
//        val filter = ByteArray(64)
//        filter.writeLongLe(0, id)
//        filter.writeLongLe(16, aId)
//        filter.writeLongLe(24, bId)
//        filter[32] = linkType.toByte()
//        filter.writeLongLe(8, ops.toLong())
//        val response = http.client.get("$url/api/$namespace/graph/list-link") {
//            header("filter", filter.toHexString())
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[listLink] ${response.status}: $reason" }
//            error("[listLink] ${response.status}: $reason")
//        }
//        return GraphListLinkRef(response.readRawBytes())
//    }
//
//    override suspend fun createListLink(
//        namespace: String,
//        aId: Long,
//        bId: Long,
//        linkType: UByte,
//    ): GraphListLinkRef {
//        val body = ByteArray(64)
//        body.writeLongLe(16, aId)
//        body.writeLongLe(24, bId)
//        body[32] = linkType.toByte()
//        val response = http.client.post("$url/api/$namespace/graph/list-link") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[createListLink] ${response.status}: $reason" }
//            error("[createListLink] ${response.status}: $reason")
//        }
//        return GraphListLinkRef(response.readRawBytes())
//    }
//
//    override suspend fun updateListLink(
//        namespace: String,
//        id: Long,
//        aId: Long,
//        bId: Long,
//        linkType: UByte,
//    ) {
//        val body = ByteArray(64)
//        body.writeLongLe(0, id)
//        body.writeLongLe(16, aId)
//        body.writeLongLe(24, bId)
//        body[32] = linkType.toByte()
//        val response = http.client.put("$url/api/$namespace/graph/list-link") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[updateListLink] ${response.status}: $reason" }
//            error("[updateListLink] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListLinkAId(
//        namespace: String,
//        id: Long,
//        aId: Long,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, aId)
//        val response = http.client.patch("$url/api/$namespace/graph/list-link/a-id") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListLinkAId] ${response.status}: $reason" }
//            error("[patchListLinkAId] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListLinkBId(
//        namespace: String,
//        id: Long,
//        bId: Long,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, bId)
//        val response = http.client.patch("$url/api/$namespace/graph/list-link/b-id") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListLinkBId] ${response.status}: $reason" }
//            error("[patchListLinkBId] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListLinkLinkType(
//        namespace: String,
//        id: Long,
//        linkType: UByte,
//    ) {
//        val body = ByteArray(9)
//        body.writeLongLe(0, id)
//        body[8] = linkType.toByte()
//        val response = http.client.patch("$url/api/$namespace/graph/list-link/link-type") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListLinkLinkType] ${response.status}: $reason" }
//            error("[patchListLinkLinkType] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun listGroup(
//        namespace: String,
//        id: Long,
//        name: String,
//        ops: ULong,
//    ): GraphListGroupRef {
//        val filter = ByteArray(64)
//        filter.writeLongLe(0, id)
//        filter.writeText(16, 32, name)
//        filter.writeLongLe(8, ops.toLong())
//        val response = http.client.get("$url/api/$namespace/graph/list-group") {
//            header("filter", filter.toHexString())
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[listGroup] ${response.status}: $reason" }
//            error("[listGroup] ${response.status}: $reason")
//        }
//        return GraphListGroupRef(response.readRawBytes())
//    }
//
//    override suspend fun createListGroup(
//        namespace: String,
//        name: String,
//    ): GraphListGroupRef {
//        val body = ByteArray(64)
//        body.writeText(16, 32, name)
//        val response = http.client.post("$url/api/$namespace/graph/list-group") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[createListGroup] ${response.status}: $reason" }
//            error("[createListGroup] ${response.status}: $reason")
//        }
//        return GraphListGroupRef(response.readRawBytes())
//    }
//
//    override suspend fun updateListGroup(
//        namespace: String,
//        id: Long,
//        name: String,
//    ) {
//        val body = ByteArray(64)
//        body.writeLongLe(0, id)
//        body.writeText(16, 32, name)
//        val response = http.client.put("$url/api/$namespace/graph/list-group") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[updateListGroup] ${response.status}: $reason" }
//            error("[updateListGroup] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListGroupName(
//        namespace: String,
//        id: Long,
//        name: String,
//    ) {
//        val body = ByteArray(40)
//        body.writeLongLe(0, id)
//        body.writeText(8, 32, name)
//        val response = http.client.patch("$url/api/$namespace/graph/list-group/name") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListGroupName] ${response.status}: $reason" }
//            error("[patchListGroupName] ${response.status}: $reason")
//        }
//    }
//}
//