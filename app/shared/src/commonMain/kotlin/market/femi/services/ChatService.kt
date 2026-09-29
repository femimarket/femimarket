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
import market.femi.models.ChatListBodyRef
import market.femi.models.ChatListPostRef
import market.femi.models.ChatListReplyRef
import market.femi.models.writeLongLe
import market.femi.models.writeText

interface ChatService {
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
    suspend fun listPost(
        id: Long = 0,
        userId: Long = 0,
        bodyId: Long = 0,
        ops: ULong = 0uL,
    ): ChatListPostRef
    suspend fun createListPost(
        userId: Long,
        bodyId: Long,
    ): ChatListPostRef
    suspend fun updateListPost(
        id: Long,
        userId: Long,
        bodyId: Long,
    )
    suspend fun patchListPostUserId(
        id: Long,
        userId: Long,
    )
    suspend fun patchListPostBodyId(
        id: Long,
        bodyId: Long,
    )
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
    suspend fun listBody(
        id: Long = 0,
        text: String = "",
        ops: ULong = 0uL,
    ): ChatListBodyRef
    suspend fun createListBody(
        text: String,
    ): ChatListBodyRef
    suspend fun updateListBody(
        id: Long,
        text: String,
    )
    suspend fun patchListBodyText(
        id: Long,
        text: String,
    )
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
    suspend fun listReply(
        id: Long = 0,
        postId: Long = 0,
        userId: Long = 0,
        bodyId: Long = 0,
        ops: ULong = 0uL,
    ): ChatListReplyRef
    suspend fun createListReply(
        postId: Long,
        userId: Long,
        bodyId: Long,
    ): ChatListReplyRef
    suspend fun updateListReply(
        id: Long,
        postId: Long,
        userId: Long,
        bodyId: Long,
    )
    suspend fun patchListReplyPostId(
        id: Long,
        postId: Long,
    )
    suspend fun patchListReplyUserId(
        id: Long,
        userId: Long,
    )
    suspend fun patchListReplyBodyId(
        id: Long,
        bodyId: Long,
    )
}

fun createRealChatService(kv: KvService, http: HttpService): ChatService = RealChatService(kv, http)

class RealChatService(
    private val kv: KvService,
    private val http: HttpService,
    private val log: LogService = createRealLogService("RealChatService"),
    private val url: String = "${kv.apiUrl}/api/chat",
) : ChatService {

    override suspend fun listPost(
        id: Long,
        userId: Long,
        bodyId: Long,
        ops: ULong,
    ): ChatListPostRef {
        val filter = ByteArray(64)
        filter.writeLongLe(0, id)
        filter.writeLongLe(16, userId)
        filter.writeLongLe(24, bodyId)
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

    override suspend fun createListPost(
        userId: Long,
        bodyId: Long,
    ): ChatListPostRef {
        val body = ByteArray(64)
        body.writeLongLe(16, userId)
        body.writeLongLe(24, bodyId)
        val response = http.client.post("$url/list-post") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListPost] ${response.status}" }
            error("[createListPost] ${response.status}")
        }
        return ChatListPostRef(response.readRawBytes())
    }

    override suspend fun updateListPost(
        id: Long,
        userId: Long,
        bodyId: Long,
    ) {
        val body = ByteArray(64)
        body.writeLongLe(0, id)
        body.writeLongLe(16, userId)
        body.writeLongLe(24, bodyId)
        val response = http.client.put("$url/list-post") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListPost] ${response.status}" }
            error("[updateListPost] ${response.status}")
        }
    }

    override suspend fun patchListPostUserId(
        id: Long,
        userId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, userId)
        val response = http.client.patch("$url/list-post/user-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListPostUserId] ${response.status}" }
            error("[patchListPostUserId] ${response.status}")
        }
    }

    override suspend fun patchListPostBodyId(
        id: Long,
        bodyId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, bodyId)
        val response = http.client.patch("$url/list-post/body-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListPostBodyId] ${response.status}" }
            error("[patchListPostBodyId] ${response.status}")
        }
    }

    override suspend fun listBody(
        id: Long,
        text: String,
        ops: ULong,
    ): ChatListBodyRef {
        val filter = ByteArray(64)
        filter.writeLongLe(0, id)
        filter.writeText(16, 40, text)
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

    override suspend fun createListBody(
        text: String,
    ): ChatListBodyRef {
        val body = ByteArray(64)
        body.writeText(16, 40, text)
        val response = http.client.post("$url/list-body") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListBody] ${response.status}" }
            error("[createListBody] ${response.status}")
        }
        return ChatListBodyRef(response.readRawBytes())
    }

    override suspend fun updateListBody(
        id: Long,
        text: String,
    ) {
        val body = ByteArray(64)
        body.writeLongLe(0, id)
        body.writeText(16, 40, text)
        val response = http.client.put("$url/list-body") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListBody] ${response.status}" }
            error("[updateListBody] ${response.status}")
        }
    }

    override suspend fun patchListBodyText(
        id: Long,
        text: String,
    ) {
        val body = ByteArray(48)
        body.writeLongLe(0, id)
        body.writeText(8, 40, text)
        val response = http.client.patch("$url/list-body/text") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListBodyText] ${response.status}" }
            error("[patchListBodyText] ${response.status}")
        }
    }

    override suspend fun listReply(
        id: Long,
        postId: Long,
        userId: Long,
        bodyId: Long,
        ops: ULong,
    ): ChatListReplyRef {
        val filter = ByteArray(64)
        filter.writeLongLe(0, id)
        filter.writeLongLe(16, postId)
        filter.writeLongLe(24, userId)
        filter.writeLongLe(32, bodyId)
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

    override suspend fun createListReply(
        postId: Long,
        userId: Long,
        bodyId: Long,
    ): ChatListReplyRef {
        val body = ByteArray(64)
        body.writeLongLe(16, postId)
        body.writeLongLe(24, userId)
        body.writeLongLe(32, bodyId)
        val response = http.client.post("$url/list-reply") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListReply] ${response.status}" }
            error("[createListReply] ${response.status}")
        }
        return ChatListReplyRef(response.readRawBytes())
    }

    override suspend fun updateListReply(
        id: Long,
        postId: Long,
        userId: Long,
        bodyId: Long,
    ) {
        val body = ByteArray(64)
        body.writeLongLe(0, id)
        body.writeLongLe(16, postId)
        body.writeLongLe(24, userId)
        body.writeLongLe(32, bodyId)
        val response = http.client.put("$url/list-reply") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListReply] ${response.status}" }
            error("[updateListReply] ${response.status}")
        }
    }

    override suspend fun patchListReplyPostId(
        id: Long,
        postId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, postId)
        val response = http.client.patch("$url/list-reply/post-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListReplyPostId] ${response.status}" }
            error("[patchListReplyPostId] ${response.status}")
        }
    }

    override suspend fun patchListReplyUserId(
        id: Long,
        userId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, userId)
        val response = http.client.patch("$url/list-reply/user-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListReplyUserId] ${response.status}" }
            error("[patchListReplyUserId] ${response.status}")
        }
    }

    override suspend fun patchListReplyBodyId(
        id: Long,
        bodyId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, bodyId)
        val response = http.client.patch("$url/list-reply/body-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListReplyBodyId] ${response.status}" }
            error("[patchListReplyBodyId] ${response.status}")
        }
    }
}
