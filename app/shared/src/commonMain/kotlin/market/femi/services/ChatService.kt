package market.femi.services

import io.ktor.client.request.get
import io.ktor.client.request.post
import io.ktor.client.request.setBody
import io.ktor.client.statement.readRawBytes
import io.ktor.http.ContentType
import io.ktor.http.contentType
import io.ktor.http.isSuccess
import market.femi.models.ChatListPostRef
import market.femi.models.ChatListPostReplyRef
import market.femi.models.ChatListReplyRef
import market.femi.models.ChatListUserPostRef
import market.femi.models.PostRef
import market.femi.models.ReplyRef
import market.femi.models.ChatCreatePostRef
import market.femi.models.ChatCreateRepliesRef
import market.femi.models.ChatCreateReplyRef
import market.femi.models.readLongLe
import market.femi.models.writeLongLe

interface ChatService {
    suspend fun createPost(body: String): ChatListPostRef
    suspend fun createReply(postId: Long, body: String): ChatListReplyRef
    suspend fun createReplies(postId: Long, body: String): ReplyRef
    suspend fun listPostReplies(postId: Long): ReplyRef
    suspend fun listPosts(): PostRef
    suspend fun listPost(): ChatListUserPostRef
    suspend fun listPostReply(postId: Long): ChatListPostReplyRef
    suspend fun listReply(): ChatListReplyRef
    suspend fun listUserPost(userId: Long): ChatListUserPostRef
    suspend fun listUserPosts(userId: Long): PostRef
}

fun createRealChatService(kv: KvService, http: HttpService): ChatService = RealChatService(kv, http)

class RealChatService(
    private val kv: KvService,
    private val http: HttpService,
    private val log: LogService = createRealLogService("RealChatService"),
    private val url: String = "${kv.apiUrl}/api/chat",
) : ChatService {

    override suspend fun createPost(body: String): ChatListPostRef {
        val response = http.client.post("$url/create-post") {
            contentType(ContentType.Application.OctetStream)
            setBody(ChatCreatePostRef().apply { populate(body) }.bytes)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createPost] ${response.status}" }
            error("[createPost] ${response.status}")
        }
        return ChatListPostRef(response.readRawBytes())
    }

    override suspend fun createReply(postId: Long, body: String): ChatListReplyRef {
        val response = http.client.post("$url/create-reply") {
            contentType(ContentType.Application.OctetStream)
            setBody(ChatCreateReplyRef().apply { populate(postId, body) }.bytes)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createReply] ${response.status}" }
            error("[createReply] ${response.status}")
        }
        return ChatListReplyRef(response.readRawBytes())
    }

    override suspend fun createReplies(postId: Long, body: String): ReplyRef {
        val response = http.client.post("$url/create-replies") {
            contentType(ContentType.Application.OctetStream)
            setBody(ChatCreateRepliesRef().apply { populate(postId.toULong(), body) }.bytes)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createReplies] ${response.status}" }
            error("[createReplies] ${response.status}")
        }
        return ReplyRef(response.readRawBytes())
    }

    override suspend fun listPostReplies(postId: Long): ReplyRef {
        val response = http.client.post("$url/list-post-replies") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(8).apply { writeLongLe(0, postId) })
        }
        if (!response.status.isSuccess()) {
            log.e { "[listPostReplies] ${response.status}" }
            error("[listPostReplies] ${response.status}")
        }
        return ReplyRef(response.readRawBytes())
    }

    override suspend fun listPosts(): PostRef {
        val response = http.client.get("$url/list-posts")
        if (!response.status.isSuccess()) {
            log.e { "[listPosts] ${response.status}" }
            error("[listPosts] ${response.status}")
        }
        return PostRef(response.readRawBytes())
    }

    override suspend fun listPost(): ChatListUserPostRef {
        val response = http.client.get("$url/list-post")
        if (!response.status.isSuccess()) {
            log.e { "[listPost] ${response.status}" }
            error("[listPost] ${response.status}")
        }
        return ChatListUserPostRef(response.readRawBytes())
    }

    override suspend fun listReply(): ChatListReplyRef {
        val response = http.client.get("$url/list-reply")
        if (!response.status.isSuccess()) {
            log.e { "[listReply] ${response.status}" }
            error("[listReply] ${response.status}")
        }
        return ChatListReplyRef(response.readRawBytes())
    }

    override suspend fun listPostReply(postId: Long): ChatListPostReplyRef {
        val response = http.client.post("$url/list-post-reply") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(8).apply { writeLongLe(0, postId) })
        }
        if (!response.status.isSuccess()) {
            log.e { "[listPostReply] ${response.status}" }
            error("[listPostReply] ${response.status}")
        }
        return ChatListPostReplyRef(response.readRawBytes())
    }

    override suspend fun listUserPost(userId: Long): ChatListUserPostRef {
        val response = http.client.post("$url/list-user-post") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(8).apply { writeLongLe(0, userId) })
        }
        if (!response.status.isSuccess()) {
            log.e { "[listUserPost] ${response.status}" }
            error("[listUserPost] ${response.status}")
        }
        return ChatListUserPostRef(response.readRawBytes())
    }

    override suspend fun listUserPosts(userId: Long): PostRef {
        val response = http.client.post("$url/list-user-posts") {
            contentType(ContentType.Application.OctetStream)
            setBody(ByteArray(8).apply { writeLongLe(0, userId) })
        }
        if (!response.status.isSuccess()) {
            log.e { "[listUserPosts] ${response.status}" }
            error("[listUserPosts] ${response.status}")
        }
        return PostRef(response.readRawBytes())
    }
}
