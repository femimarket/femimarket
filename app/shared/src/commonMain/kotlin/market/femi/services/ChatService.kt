package market.femi.services

import market.femi.chat.apis.PostsApi
import market.femi.chat.apis.RepliesApi
import market.femi.chat.models.Post
import market.femi.chat.models.PostPostPost
import market.femi.chat.models.Reply
import market.femi.chat.models.ReplyPostReply

interface ChatService {
    suspend fun posts(userId: String): List<Post>
    suspend fun post(body: String): Post
    suspend fun replies(postId: String): List<Reply>
    suspend fun reply(postId: String, body: String): Reply
}

fun createRealChatService(kv: KvService, http: HttpService): ChatService = RealOpenApiChatService(kv, http)

class RealOpenApiChatService(
    private val kv: KvService,
    private val http: HttpService,
    private val log: LogService = createRealLogService("RealOpenApiChatService"),
    private val url: String = "${kv.apiUrl}/api/chat",
) : ChatService {

    override suspend fun posts(userId: String): List<Post> {
        val response = PostsApi(url, http.client).userId(userId)
        if (!response.success) {
            log.e { "[posts] ${response.status}" }
            error("[posts] ${response.status}")
        }
        return response.body()
    }

    override suspend fun post(body: String): Post {
        val response = PostsApi(url, http.client).post(PostPostPost(body = body))
        if (!response.success) {
            log.e { "[post] ${response.status}" }
            error("[post] ${response.status}")
        }
        return response.body()
    }

    override suspend fun replies(postId: String): List<Reply> {
        val response = RepliesApi(url, http.client).postId(postId)
        if (!response.success) {
            log.e { "[replies] ${response.status}" }
            error("[replies] ${response.status}")
        }
        return response.body()
    }

    override suspend fun reply(postId: String, body: String): Reply {
        val response = RepliesApi(url, http.client).reply(ReplyPostReply(body = body, postId = postId))
        if (!response.success) {
            log.e { "[reply] ${response.status}" }
            error("[reply] ${response.status}")
        }
        return response.body()
    }
}
