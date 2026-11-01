//package market.femi.services
//
//import io.ktor.client.request.forms.InputProvider
//import io.ktor.client.request.forms.formData
//import io.ktor.client.request.forms.submitFormWithBinaryData
//import io.ktor.client.request.get
//import io.ktor.client.request.header
//import io.ktor.client.request.patch
//import io.ktor.client.request.post
//import io.ktor.client.request.put
//import io.ktor.client.request.setBody
//import io.ktor.client.statement.bodyAsText
//import io.ktor.client.statement.readRawBytes
//import io.ktor.http.ContentType
//import io.ktor.http.HttpMethod
//import io.ktor.http.contentType
//import io.ktor.http.isSuccess
//import io.ktor.utils.io.core.ByteReadPacket
//import market.femi.models.ChatListPostRef
//import market.femi.models.ChatListReadRef
//import market.femi.models.ChatListReplyRef
//import market.femi.models.ChatPinRef
//import market.femi.models.writeLongLe
//
//interface ChatService {
//    object ListPost {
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
//        const val OPS_POST_TYPE_EQ: ULong = 0x40uL
//        const val OPS_POST_TYPE_GT: ULong = 0x80uL
//        const val OPS_POST_TYPE_GTE: ULong = 0xC0uL
//        const val OPS_POST_TYPE_LT: ULong = 0x100uL
//        const val OPS_POST_TYPE_LTE: ULong = 0x140uL
//        const val OPS_TIMESTAMP_EQ: ULong = 0x200uL
//        const val OPS_TIMESTAMP_GT: ULong = 0x400uL
//        const val OPS_TIMESTAMP_GTE: ULong = 0x600uL
//        const val OPS_TIMESTAMP_LT: ULong = 0x800uL
//        const val OPS_TIMESTAMP_LTE: ULong = 0xA00uL
//    }
//    suspend fun listPost(
//        namespace: String,
//        id: Long = 0,
//        userId: Long = 0,
//        postType: UByte = 0u,
//        timestamp: ULong = 0uL,
//        ops: ULong = 0uL,
//    ): ChatListPostRef
//    suspend fun createListPost(
//        namespace: String,
//        userId: Long,
//        postType: UByte,
//        timestamp: ULong,
//    ): ChatListPostRef
//    suspend fun updateListPost(
//        namespace: String,
//        id: Long,
//        userId: Long,
//        postType: UByte,
//        timestamp: ULong,
//    )
//    suspend fun patchListPostUserId(
//        namespace: String,
//        id: Long,
//        userId: Long,
//    )
//    suspend fun patchListPostPostType(
//        namespace: String,
//        id: Long,
//        postType: UByte,
//    )
//    suspend fun patchListPostTimestamp(
//        namespace: String,
//        id: Long,
//        timestamp: ULong,
//    )
//    object ListReply {
//        const val OPS_ID_EQ: ULong = 0x1uL
//        const val OPS_ID_GT: ULong = 0x2uL
//        const val OPS_ID_GTE: ULong = 0x3uL
//        const val OPS_ID_LT: ULong = 0x4uL
//        const val OPS_ID_LTE: ULong = 0x5uL
//        const val OPS_POST_ID_EQ: ULong = 0x8uL
//        const val OPS_POST_ID_GT: ULong = 0x10uL
//        const val OPS_POST_ID_GTE: ULong = 0x18uL
//        const val OPS_POST_ID_LT: ULong = 0x20uL
//        const val OPS_POST_ID_LTE: ULong = 0x28uL
//        const val OPS_USER_ID_EQ: ULong = 0x40uL
//        const val OPS_USER_ID_GT: ULong = 0x80uL
//        const val OPS_USER_ID_GTE: ULong = 0xC0uL
//        const val OPS_USER_ID_LT: ULong = 0x100uL
//        const val OPS_USER_ID_LTE: ULong = 0x140uL
//        const val OPS_ASSET_ID_EQ: ULong = 0x200uL
//        const val OPS_ASSET_ID_GT: ULong = 0x400uL
//        const val OPS_ASSET_ID_GTE: ULong = 0x600uL
//        const val OPS_ASSET_ID_LT: ULong = 0x800uL
//        const val OPS_ASSET_ID_LTE: ULong = 0xA00uL
//    }
//    suspend fun listReply(
//        namespace: String,
//        id: Long = 0,
//        postId: Long = 0,
//        userId: Long = 0,
//        assetId: Long = 0,
//        ops: ULong = 0uL,
//    ): ChatListReplyRef
//    suspend fun createListReply(
//        namespace: String,
//        postId: Long,
//        userId: Long,
//        assetId: Long,
//    ): ChatListReplyRef
//    suspend fun updateListReply(
//        namespace: String,
//        id: Long,
//        postId: Long,
//        userId: Long,
//        assetId: Long,
//    )
//    suspend fun patchListReplyPostId(
//        namespace: String,
//        id: Long,
//        postId: Long,
//    )
//    suspend fun patchListReplyUserId(
//        namespace: String,
//        id: Long,
//        userId: Long,
//    )
//    suspend fun patchListReplyAssetId(
//        namespace: String,
//        id: Long,
//        assetId: Long,
//    )
//    object ListRead {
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
//        const val OPS_POST_ID_EQ: ULong = 0x40uL
//        const val OPS_POST_ID_GT: ULong = 0x80uL
//        const val OPS_POST_ID_GTE: ULong = 0xC0uL
//        const val OPS_POST_ID_LT: ULong = 0x100uL
//        const val OPS_POST_ID_LTE: ULong = 0x140uL
//        const val OPS_TIMESTAMP_EQ: ULong = 0x200uL
//        const val OPS_TIMESTAMP_GT: ULong = 0x400uL
//        const val OPS_TIMESTAMP_GTE: ULong = 0x600uL
//        const val OPS_TIMESTAMP_LT: ULong = 0x800uL
//        const val OPS_TIMESTAMP_LTE: ULong = 0xA00uL
//    }
//    suspend fun listRead(
//        namespace: String,
//        id: Long = 0,
//        userId: Long = 0,
//        postId: Long = 0,
//        timestamp: ULong = 0uL,
//        ops: ULong = 0uL,
//    ): ChatListReadRef
//    suspend fun createListRead(
//        namespace: String,
//        userId: Long,
//        postId: Long,
//        timestamp: ULong,
//    ): ChatListReadRef
//    suspend fun updateListRead(
//        namespace: String,
//        id: Long,
//        userId: Long,
//        postId: Long,
//        timestamp: ULong,
//    )
//    suspend fun patchListReadUserId(
//        namespace: String,
//        id: Long,
//        userId: Long,
//    )
//    suspend fun patchListReadPostId(
//        namespace: String,
//        id: Long,
//        postId: Long,
//    )
//    suspend fun patchListReadTimestamp(
//        namespace: String,
//        id: Long,
//        timestamp: ULong,
//    )
//    object Pin {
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
//        const val OPS_POST_ID_EQ: ULong = 0x40uL
//        const val OPS_POST_ID_GT: ULong = 0x80uL
//        const val OPS_POST_ID_GTE: ULong = 0xC0uL
//        const val OPS_POST_ID_LT: ULong = 0x100uL
//        const val OPS_POST_ID_LTE: ULong = 0x140uL
//        const val OPS_PINNED_EQ: ULong = 0x200uL
//        const val OPS_PINNED_GT: ULong = 0x400uL
//        const val OPS_PINNED_GTE: ULong = 0x600uL
//        const val OPS_PINNED_LT: ULong = 0x800uL
//        const val OPS_PINNED_LTE: ULong = 0xA00uL
//    }
//    suspend fun pin(
//        namespace: String,
//        id: Long = 0,
//        userId: Long = 0,
//        postId: Long = 0,
//        pinned: UByte = 0u,
//        ops: ULong = 0uL,
//    ): ChatPinRef
//    suspend fun createPin(
//        namespace: String,
//        userId: Long,
//        postId: Long,
//        pinned: UByte,
//    ): ChatPinRef
//    suspend fun updatePin(
//        namespace: String,
//        id: Long,
//        userId: Long,
//        postId: Long,
//        pinned: UByte,
//    )
//    suspend fun patchPinUserId(
//        namespace: String,
//        id: Long,
//        userId: Long,
//    )
//    suspend fun patchPinPostId(
//        namespace: String,
//        id: Long,
//        postId: Long,
//    )
//    suspend fun patchPinPinned(
//        namespace: String,
//        id: Long,
//        pinned: UByte,
//    )
//    suspend fun reply(
//        namespace: String,
//        postId: Long,
//        linkType: UByte,
//        bytes: ByteArray,
//    ): String
//    suspend fun listPostFilter(
//        namespace: String,
//        bytes: ByteArray,
//    ): ByteArray
//}
//
//fun createRealChatService(kv: KvService, http: HttpService): ChatService = RealChatService(kv, http)
//
//class RealChatService(
//    private val kv: KvService,
//    private val http: HttpService,
//    private val logger: LoggerService = createRealLoggerService("RealChatService"),
//    private val url: String = kv.apiUrl,
//) : ChatService {
//
//    override suspend fun listPost(
//        namespace: String,
//        id: Long,
//        userId: Long,
//        postType: UByte,
//        timestamp: ULong,
//        ops: ULong,
//    ): ChatListPostRef {
//        val filter = ByteArray(64)
//        filter.writeLongLe(0, id)
//        filter.writeLongLe(16, userId)
//        filter[24] = postType.toByte()
//        filter.writeLongLe(32, timestamp.toLong())
//        filter.writeLongLe(8, ops.toLong())
//        val response = http.client.get("$url/api/$namespace/chat/list-post") {
//            header("filter", filter.toHexString())
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[listPost] ${response.status}: $reason" }
//            error("[listPost] ${response.status}: $reason")
//        }
//        return ChatListPostRef(response.readRawBytes())
//    }
//
//    override suspend fun createListPost(
//        namespace: String,
//        userId: Long,
//        postType: UByte,
//        timestamp: ULong,
//    ): ChatListPostRef {
//        val body = ByteArray(64)
//        body.writeLongLe(16, userId)
//        body[24] = postType.toByte()
//        body.writeLongLe(32, timestamp.toLong())
//        val response = http.client.post("$url/api/$namespace/chat/list-post") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[createListPost] ${response.status}: $reason" }
//            error("[createListPost] ${response.status}: $reason")
//        }
//        return ChatListPostRef(response.readRawBytes())
//    }
//
//    override suspend fun updateListPost(
//        namespace: String,
//        id: Long,
//        userId: Long,
//        postType: UByte,
//        timestamp: ULong,
//    ) {
//        val body = ByteArray(64)
//        body.writeLongLe(0, id)
//        body.writeLongLe(16, userId)
//        body[24] = postType.toByte()
//        body.writeLongLe(32, timestamp.toLong())
//        val response = http.client.put("$url/api/$namespace/chat/list-post") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[updateListPost] ${response.status}: $reason" }
//            error("[updateListPost] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListPostUserId(
//        namespace: String,
//        id: Long,
//        userId: Long,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, userId)
//        val response = http.client.patch("$url/api/$namespace/chat/list-post/user-id") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListPostUserId] ${response.status}: $reason" }
//            error("[patchListPostUserId] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListPostPostType(
//        namespace: String,
//        id: Long,
//        postType: UByte,
//    ) {
//        val body = ByteArray(9)
//        body.writeLongLe(0, id)
//        body[8] = postType.toByte()
//        val response = http.client.patch("$url/api/$namespace/chat/list-post/post-type") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListPostPostType] ${response.status}: $reason" }
//            error("[patchListPostPostType] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListPostTimestamp(
//        namespace: String,
//        id: Long,
//        timestamp: ULong,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, timestamp.toLong())
//        val response = http.client.patch("$url/api/$namespace/chat/list-post/timestamp") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListPostTimestamp] ${response.status}: $reason" }
//            error("[patchListPostTimestamp] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun listReply(
//        namespace: String,
//        id: Long,
//        postId: Long,
//        userId: Long,
//        assetId: Long,
//        ops: ULong,
//    ): ChatListReplyRef {
//        val filter = ByteArray(64)
//        filter.writeLongLe(0, id)
//        filter.writeLongLe(16, postId)
//        filter.writeLongLe(24, userId)
//        filter.writeLongLe(32, assetId)
//        filter.writeLongLe(8, ops.toLong())
//        val response = http.client.get("$url/api/$namespace/chat/list-reply") {
//            header("filter", filter.toHexString())
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[listReply] ${response.status}: $reason" }
//            error("[listReply] ${response.status}: $reason")
//        }
//        return ChatListReplyRef(response.readRawBytes())
//    }
//
//    override suspend fun createListReply(
//        namespace: String,
//        postId: Long,
//        userId: Long,
//        assetId: Long,
//    ): ChatListReplyRef {
//        val body = ByteArray(64)
//        body.writeLongLe(16, postId)
//        body.writeLongLe(24, userId)
//        body.writeLongLe(32, assetId)
//        val response = http.client.post("$url/api/$namespace/chat/list-reply") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[createListReply] ${response.status}: $reason" }
//            error("[createListReply] ${response.status}: $reason")
//        }
//        return ChatListReplyRef(response.readRawBytes())
//    }
//
//    override suspend fun updateListReply(
//        namespace: String,
//        id: Long,
//        postId: Long,
//        userId: Long,
//        assetId: Long,
//    ) {
//        val body = ByteArray(64)
//        body.writeLongLe(0, id)
//        body.writeLongLe(16, postId)
//        body.writeLongLe(24, userId)
//        body.writeLongLe(32, assetId)
//        val response = http.client.put("$url/api/$namespace/chat/list-reply") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[updateListReply] ${response.status}: $reason" }
//            error("[updateListReply] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListReplyPostId(
//        namespace: String,
//        id: Long,
//        postId: Long,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, postId)
//        val response = http.client.patch("$url/api/$namespace/chat/list-reply/post-id") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListReplyPostId] ${response.status}: $reason" }
//            error("[patchListReplyPostId] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListReplyUserId(
//        namespace: String,
//        id: Long,
//        userId: Long,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, userId)
//        val response = http.client.patch("$url/api/$namespace/chat/list-reply/user-id") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListReplyUserId] ${response.status}: $reason" }
//            error("[patchListReplyUserId] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListReplyAssetId(
//        namespace: String,
//        id: Long,
//        assetId: Long,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, assetId)
//        val response = http.client.patch("$url/api/$namespace/chat/list-reply/asset-id") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListReplyAssetId] ${response.status}: $reason" }
//            error("[patchListReplyAssetId] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun listRead(
//        namespace: String,
//        id: Long,
//        userId: Long,
//        postId: Long,
//        timestamp: ULong,
//        ops: ULong,
//    ): ChatListReadRef {
//        val filter = ByteArray(64)
//        filter.writeLongLe(0, id)
//        filter.writeLongLe(16, userId)
//        filter.writeLongLe(24, postId)
//        filter.writeLongLe(32, timestamp.toLong())
//        filter.writeLongLe(8, ops.toLong())
//        val response = http.client.get("$url/api/$namespace/chat/list-read") {
//            header("filter", filter.toHexString())
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[listRead] ${response.status}: $reason" }
//            error("[listRead] ${response.status}: $reason")
//        }
//        return ChatListReadRef(response.readRawBytes())
//    }
//
//    override suspend fun createListRead(
//        namespace: String,
//        userId: Long,
//        postId: Long,
//        timestamp: ULong,
//    ): ChatListReadRef {
//        val body = ByteArray(64)
//        body.writeLongLe(16, userId)
//        body.writeLongLe(24, postId)
//        body.writeLongLe(32, timestamp.toLong())
//        val response = http.client.post("$url/api/$namespace/chat/list-read") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[createListRead] ${response.status}: $reason" }
//            error("[createListRead] ${response.status}: $reason")
//        }
//        return ChatListReadRef(response.readRawBytes())
//    }
//
//    override suspend fun updateListRead(
//        namespace: String,
//        id: Long,
//        userId: Long,
//        postId: Long,
//        timestamp: ULong,
//    ) {
//        val body = ByteArray(64)
//        body.writeLongLe(0, id)
//        body.writeLongLe(16, userId)
//        body.writeLongLe(24, postId)
//        body.writeLongLe(32, timestamp.toLong())
//        val response = http.client.put("$url/api/$namespace/chat/list-read") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[updateListRead] ${response.status}: $reason" }
//            error("[updateListRead] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListReadUserId(
//        namespace: String,
//        id: Long,
//        userId: Long,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, userId)
//        val response = http.client.patch("$url/api/$namespace/chat/list-read/user-id") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListReadUserId] ${response.status}: $reason" }
//            error("[patchListReadUserId] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListReadPostId(
//        namespace: String,
//        id: Long,
//        postId: Long,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, postId)
//        val response = http.client.patch("$url/api/$namespace/chat/list-read/post-id") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListReadPostId] ${response.status}: $reason" }
//            error("[patchListReadPostId] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchListReadTimestamp(
//        namespace: String,
//        id: Long,
//        timestamp: ULong,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, timestamp.toLong())
//        val response = http.client.patch("$url/api/$namespace/chat/list-read/timestamp") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchListReadTimestamp] ${response.status}: $reason" }
//            error("[patchListReadTimestamp] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun pin(
//        namespace: String,
//        id: Long,
//        userId: Long,
//        postId: Long,
//        pinned: UByte,
//        ops: ULong,
//    ): ChatPinRef {
//        val filter = ByteArray(64)
//        filter.writeLongLe(0, id)
//        filter.writeLongLe(16, userId)
//        filter.writeLongLe(24, postId)
//        filter[32] = pinned.toByte()
//        filter.writeLongLe(8, ops.toLong())
//        val response = http.client.get("$url/api/$namespace/chat/pin") {
//            header("filter", filter.toHexString())
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[pin] ${response.status}: $reason" }
//            error("[pin] ${response.status}: $reason")
//        }
//        return ChatPinRef(response.readRawBytes())
//    }
//
//    override suspend fun createPin(
//        namespace: String,
//        userId: Long,
//        postId: Long,
//        pinned: UByte,
//    ): ChatPinRef {
//        val body = ByteArray(64)
//        body.writeLongLe(16, userId)
//        body.writeLongLe(24, postId)
//        body[32] = pinned.toByte()
//        val response = http.client.post("$url/api/$namespace/chat/pin") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[createPin] ${response.status}: $reason" }
//            error("[createPin] ${response.status}: $reason")
//        }
//        return ChatPinRef(response.readRawBytes())
//    }
//
//    override suspend fun updatePin(
//        namespace: String,
//        id: Long,
//        userId: Long,
//        postId: Long,
//        pinned: UByte,
//    ) {
//        val body = ByteArray(64)
//        body.writeLongLe(0, id)
//        body.writeLongLe(16, userId)
//        body.writeLongLe(24, postId)
//        body[32] = pinned.toByte()
//        val response = http.client.put("$url/api/$namespace/chat/pin") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[updatePin] ${response.status}: $reason" }
//            error("[updatePin] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchPinUserId(
//        namespace: String,
//        id: Long,
//        userId: Long,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, userId)
//        val response = http.client.patch("$url/api/$namespace/chat/pin/user-id") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchPinUserId] ${response.status}: $reason" }
//            error("[patchPinUserId] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchPinPostId(
//        namespace: String,
//        id: Long,
//        postId: Long,
//    ) {
//        val body = ByteArray(16)
//        body.writeLongLe(0, id)
//        body.writeLongLe(8, postId)
//        val response = http.client.patch("$url/api/$namespace/chat/pin/post-id") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchPinPostId] ${response.status}: $reason" }
//            error("[patchPinPostId] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun patchPinPinned(
//        namespace: String,
//        id: Long,
//        pinned: UByte,
//    ) {
//        val body = ByteArray(9)
//        body.writeLongLe(0, id)
//        body[8] = pinned.toByte()
//        val response = http.client.patch("$url/api/$namespace/chat/pin/pinned") {
//            contentType(ContentType.Application.OctetStream)
//            setBody(body)
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[patchPinPinned] ${response.status}: $reason" }
//            error("[patchPinPinned] ${response.status}: $reason")
//        }
//    }
//
//    override suspend fun reply(
//        namespace: String,
//        postId: Long,
//        linkType: UByte,
//        bytes: ByteArray,
//    ): String {
//        val body = ByteArray(64)
//        body.writeLongLe(0, postId)
//        body[8] = linkType.toByte()
//        val response = http.client.submitFormWithBinaryData(
//            url = "$url/api/$namespace/chat/reply",
//            formData = formData {
//                append(
//                    "dto",
//                    InputProvider(body.size.toLong()) { ByteReadPacket(body) },
//                )
//                append(
//                    "file",
//                    InputProvider(bytes.size.toLong()) { ByteReadPacket(bytes) },
//                )
//            },
//        ) {
//            method = HttpMethod.Post
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[reply] ${response.status}: $reason" }
//            error("[reply] ${response.status}: $reason")
//        }
//        return response.bodyAsText()
//    }
//
//    override suspend fun listPostFilter(
//        namespace: String,
//        bytes: ByteArray,
//    ): ByteArray {
//        val body = ByteArray(64)
//        val response = http.client.submitFormWithBinaryData(
//            url = "$url/api/$namespace/chat/list-post-filter",
//            formData = formData {
//                append(
//                    "dto",
//                    InputProvider(body.size.toLong()) { ByteReadPacket(body) },
//                )
//                append(
//                    "file",
//                    InputProvider(bytes.size.toLong()) { ByteReadPacket(bytes) },
//                )
//            },
//        ) {
//            method = HttpMethod.Post
//        }
//        if (!response.status.isSuccess()) {
//            val reason = response.bodyAsText()
//            logger.e { "[listPostFilter] ${response.status}: $reason" }
//            error("[listPostFilter] ${response.status}: $reason")
//        }
//        return response.readRawBytes()
//    }
//}
//