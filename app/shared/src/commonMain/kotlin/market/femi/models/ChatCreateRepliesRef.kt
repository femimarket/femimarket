package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_POST_ID = 0
private const val OFF_BODY = 8

private const val LEN_BODY = 1120

const val CHAT_CREATE_REPLIES_STRIDE = 1128

@JvmInline
value class ChatCreateRepliesRef(val bytes: ByteArray) {

    companion object {
        operator fun invoke(): ChatCreateRepliesRef = ChatCreateRepliesRef(ByteArray(CHAT_CREATE_REPLIES_STRIDE))
    }

    val postId: ULong get() = bytes.readLongLe(OFF_POST_ID).toULong()

    val body: String get() = bytes.text(OFF_BODY, LEN_BODY)

    fun populate(postId: ULong, body: String) {
        bytes.writeLongLe(OFF_POST_ID, postId.toLong())
        bytes.writeText(OFF_BODY, LEN_BODY, body)
    }
}
