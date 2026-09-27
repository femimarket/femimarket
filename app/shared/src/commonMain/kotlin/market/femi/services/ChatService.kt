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
    }

fun createRealChatService(kv: KvService, http: HttpService): ChatService = RealChatService(kv, http)

class RealChatService(
    private val kv: KvService,
    private val http: HttpService,
    private val log: LogService = createRealLogService("RealChatService"),
    private val url: String = "${kv.apiUrl}/api/chat",
) : ChatService {

    }
