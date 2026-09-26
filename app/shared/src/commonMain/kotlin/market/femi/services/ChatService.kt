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
import market.femi.models.CHAT_LIST_BODY_STRIDE
import market.femi.models.CHAT_LIST_POST_STRIDE
import market.femi.models.CHAT_LIST_REPLY_STRIDE
import market.femi.models.ChatListBodyRef
import market.femi.models.ChatListPostRef
import market.femi.models.ChatListReplyRef
import market.femi.models.writeLongLe
import market.femi.models.writeText

interface ChatService {
    object ListBody {
        const val OPS_ID_EQ: ULong = 0x1uL
        const val OPS_ID_GT: ULong = 0x2uL
        const val OPS_ID_GTE: ULong = 0x3uL
        const val OPS_ID_LT: ULong = 0x4uL
        const val OPS_ID_LTE: ULong = 0x5uL
        const val OPS_TEXT_EQ: ULong = 0x8uL
        const val OPS_TEXT_STARTS_WITH: ULong = 0x30uL
        const val OPS_TEXT_CONTAINS: ULong = 0x38uL
    }
    object ListPost {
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
        const val OPS_BODY_ID_EQ: ULong = 0x40uL
        const val OPS_BODY_ID_GT: ULong = 0x80uL
        const val OPS_BODY_ID_GTE: ULong = 0xC0uL
        const val OPS_BODY_ID_LT: ULong = 0x100uL
        const val OPS_BODY_ID_LTE: ULong = 0x140uL
    }
    object ListReply {
        const val OPS_ID_EQ: ULong = 0x1uL
        const val OPS_ID_GT: ULong = 0x2uL
        const val OPS_ID_GTE: ULong = 0x3uL
        const val OPS_ID_LT: ULong = 0x4uL
        const val OPS_ID_LTE: ULong = 0x5uL
        const val OPS_POST_ID_EQ: ULong = 0x8uL
        const val OPS_POST_ID_GT: ULong = 0x10uL
        const val OPS_POST_ID_GTE: ULong = 0x18uL
        const val OPS_POST_ID_LT: ULong = 0x20uL
        const val OPS_POST_ID_LTE: ULong = 0x28uL
        const val OPS_USER_ID_EQ: ULong = 0x40uL
        const val OPS_USER_ID_GT: ULong = 0x80uL
        const val OPS_USER_ID_GTE: ULong = 0xC0uL
        const val OPS_USER_ID_LT: ULong = 0x100uL
        const val OPS_USER_ID_LTE: ULong = 0x140uL
        const val OPS_BODY_ID_EQ: ULong = 0x200uL
        const val OPS_BODY_ID_GT: ULong = 0x400uL
        const val OPS_BODY_ID_GTE: ULong = 0x600uL
        const val OPS_BODY_ID_LT: ULong = 0x800uL
        const val OPS_BODY_ID_LTE: ULong = 0xA00uL
    }
    suspend fun listBody(
        id: Long = 0,
        text: String = "",
        ops: ULong = 0uL,
    ): ChatListBodyRef
    suspend fun createListBody(text: String): ChatListBodyRef
    suspend fun updateListBody(id: Long, text: String)
    suspend fun patchListBodyText(id: Long, text: String)
    suspend fun listPost(
        id: Long = 0,
        userId: Long = 0,
        bodyId: Long = 0,
        ops: ULong = 0uL,
    ): ChatListPostRef
    suspend fun createListPost(userId: Long, bodyId: Long): ChatListPostRef
    suspend fun updateListPost(id: Long, userId: Long, bodyId: Long)
    suspend fun patchListPostUserId(id: Long, userId: Long)
    suspend fun patchListPostBodyId(id: Long, bodyId: Long)
    suspend fun listReply(
        id: Long = 0,
        postId: Long = 0,
        userId: Long = 0,
        bodyId: Long = 0,
        ops: ULong = 0uL,
    ): ChatListReplyRef
    suspend fun createListReply(postId: Long, userId: Long, bodyId: Long): ChatListReplyRef
    suspend fun updateListReply(id: Long, postId: Long, userId: Long, bodyId: Long)
    suspend fun patchListReplyPostId(id: Long, postId: Long)
    suspend fun patchListReplyUserId(id: Long, userId: Long)
    suspend fun patchListReplyBodyId(id: Long, bodyId: Long)
}

fun createRealChatService(kv: KvService, http: HttpService): ChatService = RealChatService(kv, http)

class RealChatService(
    private val kv: KvService,
    private val http: HttpService,
    private val log: LogService = createRealLogService("RealChatService"),
    private val url: String = "${kv.apiUrl}/api/chat",
) : ChatService {

    override suspend fun listBody(
        id: Long,
        text: String,
        ops: ULong,
    ): ChatListBodyRef {
        val filter = ChatListBodyRef(ByteArray(CHAT_LIST_BODY_STRIDE)).apply { write(id = id.toULong(), text = text) }.bytes
        filter.writeLongLe(8, ops.toLong())
        val response = http.client.get("$url/list-body") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            log.e { "[listBody] ${response.status}" }
            error("[listBody] ${response.status}")
        }
        return ChatListBodyRef(response.readRawBytes())
    }

    override suspend fun createListBody(text: String): ChatListBodyRef {
        val response = http.client.post("$url/list-body") {
            contentType(ContentType.Application.OctetStream)
            setBody(ChatListBodyRef(ByteArray(CHAT_LIST_BODY_STRIDE)).apply { write(text = text) }.bytes)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListBody] ${response.status}" }
            error("[createListBody] ${response.status}")
        }
        return ChatListBodyRef(response.readRawBytes())
    }

    override suspend fun updateListBody(id: Long, text: String) {
        val response = http.client.put("$url/list-body") {
            contentType(ContentType.Application.OctetStream)
            setBody(ChatListBodyRef(ByteArray(CHAT_LIST_BODY_STRIDE)).apply { write(id = id.toULong(), text = text) }.bytes)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListBody] ${response.status}" }
            error("[updateListBody] ${response.status}")
        }
    }

    override suspend fun patchListBodyText(id: Long, text: String) {
        val response = http.client.patch("$url/list-body/text") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(48).apply { writeLongLe(0, id); writeText(8, 40, text) })
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListBodyText] ${response.status}" }
            error("[patchListBodyText] ${response.status}")
        }
    }

    override suspend fun listPost(
        id: Long,
        userId: Long,
        bodyId: Long,
        ops: ULong,
    ): ChatListPostRef {
        val filter = ChatListPostRef(ByteArray(CHAT_LIST_POST_STRIDE)).apply { write(id = id.toULong(), userId = userId.toULong(), bodyId = bodyId.toULong()) }.bytes
        filter.writeLongLe(8, ops.toLong())
        val response = http.client.get("$url/list-post") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            log.e { "[listPost] ${response.status}" }
            error("[listPost] ${response.status}")
        }
        return ChatListPostRef(response.readRawBytes())
    }

    override suspend fun createListPost(userId: Long, bodyId: Long): ChatListPostRef {
        val response = http.client.post("$url/list-post") {
            contentType(ContentType.Application.OctetStream)
            setBody(ChatListPostRef(ByteArray(CHAT_LIST_POST_STRIDE)).apply { write(userId = userId.toULong(), bodyId = bodyId.toULong()) }.bytes)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListPost] ${response.status}" }
            error("[createListPost] ${response.status}")
        }
        return ChatListPostRef(response.readRawBytes())
    }

    override suspend fun updateListPost(id: Long, userId: Long, bodyId: Long) {
        val response = http.client.put("$url/list-post") {
            contentType(ContentType.Application.OctetStream)
            setBody(ChatListPostRef(ByteArray(CHAT_LIST_POST_STRIDE)).apply { write(id = id.toULong(), userId = userId.toULong(), bodyId = bodyId.toULong()) }.bytes)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListPost] ${response.status}" }
            error("[updateListPost] ${response.status}")
        }
    }

    override suspend fun patchListPostUserId(id: Long, userId: Long) {
        val response = http.client.patch("$url/list-post/user-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(16).apply { writeLongLe(0, id); writeLongLe(8, userId) })
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListPostUserId] ${response.status}" }
            error("[patchListPostUserId] ${response.status}")
        }
    }

    override suspend fun patchListPostBodyId(id: Long, bodyId: Long) {
        val response = http.client.patch("$url/list-post/body-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(16).apply { writeLongLe(0, id); writeLongLe(8, bodyId) })
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListPostBodyId] ${response.status}" }
            error("[patchListPostBodyId] ${response.status}")
        }
    }

    override suspend fun listReply(
        id: Long,
        postId: Long,
        userId: Long,
        bodyId: Long,
        ops: ULong,
    ): ChatListReplyRef {
        val filter = ChatListReplyRef(ByteArray(CHAT_LIST_REPLY_STRIDE)).apply { write(id = id.toULong(), postId = postId.toULong(), userId = userId.toULong(), bodyId = bodyId.toULong()) }.bytes
        filter.writeLongLe(8, ops.toLong())
        val response = http.client.get("$url/list-reply") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            log.e { "[listReply] ${response.status}" }
            error("[listReply] ${response.status}")
        }
        return ChatListReplyRef(response.readRawBytes())
    }

    override suspend fun createListReply(postId: Long, userId: Long, bodyId: Long): ChatListReplyRef {
        val response = http.client.post("$url/list-reply") {
            contentType(ContentType.Application.OctetStream)
            setBody(ChatListReplyRef(ByteArray(CHAT_LIST_REPLY_STRIDE)).apply { write(postId = postId.toULong(), userId = userId.toULong(), bodyId = bodyId.toULong()) }.bytes)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListReply] ${response.status}" }
            error("[createListReply] ${response.status}")
        }
        return ChatListReplyRef(response.readRawBytes())
    }

    override suspend fun updateListReply(id: Long, postId: Long, userId: Long, bodyId: Long) {
        val response = http.client.put("$url/list-reply") {
            contentType(ContentType.Application.OctetStream)
            setBody(ChatListReplyRef(ByteArray(CHAT_LIST_REPLY_STRIDE)).apply { write(id = id.toULong(), postId = postId.toULong(), userId = userId.toULong(), bodyId = bodyId.toULong()) }.bytes)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListReply] ${response.status}" }
            error("[updateListReply] ${response.status}")
        }
    }

    override suspend fun patchListReplyPostId(id: Long, postId: Long) {
        val response = http.client.patch("$url/list-reply/post-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(16).apply { writeLongLe(0, id); writeLongLe(8, postId) })
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListReplyPostId] ${response.status}" }
            error("[patchListReplyPostId] ${response.status}")
        }
    }

    override suspend fun patchListReplyUserId(id: Long, userId: Long) {
        val response = http.client.patch("$url/list-reply/user-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(16).apply { writeLongLe(0, id); writeLongLe(8, userId) })
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListReplyUserId] ${response.status}" }
            error("[patchListReplyUserId] ${response.status}")
        }
    }

    override suspend fun patchListReplyBodyId(id: Long, bodyId: Long) {
        val response = http.client.patch("$url/list-reply/body-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(16).apply { writeLongLe(0, id); writeLongLe(8, bodyId) })
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListReplyBodyId] ${response.status}" }
            error("[patchListReplyBodyId] ${response.status}")
        }
    }
}
