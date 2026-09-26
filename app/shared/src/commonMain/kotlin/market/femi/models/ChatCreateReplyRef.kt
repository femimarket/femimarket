package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_POST_ID = 8
private const val OFF_BODY_ID = 16
private const val OFF_PAD = 24

const val CHAT_CREATE_REPLY_STRIDE = 64

@JvmInline
value class ChatCreateReplyRef(val bytes: ByteArray) {

    companion object {
        operator fun invoke(): ChatCreateReplyRef = ChatCreateReplyRef(ByteArray(CHAT_CREATE_REPLY_STRIDE))
    }

    val id: ULong get() = bytes.readLongLe(OFF_ID).toULong()

    val postId: ULong get() = bytes.readLongLe(OFF_POST_ID).toULong()

    val bodyId: ULong get() = bytes.readLongLe(OFF_BODY_ID).toULong()

    val pad: Int get() = OFF_PAD

    fun populate(postId: ULong, bodyId: ULong) {
        bytes.writeLongLe(OFF_POST_ID, postId.toLong())
        bytes.writeLongLe(OFF_BODY_ID, bodyId.toLong())
    }
}
