package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_POST_ID = 0
private const val OFF_BODY = 8

private const val LEN_BODY = 1120

const val CHAT_CREATE_REPLY_STRIDE = 1128

@JvmInline
value class ChatCreateReplyRef(val bytes: ByteArray) {

    companion object {
        operator fun invoke(): ChatCreateReplyRef = ChatCreateReplyRef(ByteArray(CHAT_CREATE_REPLY_STRIDE))
    }

    val postId: ULong get() = bytes.readLongLe(OFF_POST_ID).toULong()

    val body: String get() = bytes.text(OFF_BODY, LEN_BODY)

    fun populate(postId: Long, body: String) {
        bytes.writeLongLe(OFF_POST_ID, postId)
        bytes.writeText(OFF_BODY, LEN_BODY, body)
    }
}
