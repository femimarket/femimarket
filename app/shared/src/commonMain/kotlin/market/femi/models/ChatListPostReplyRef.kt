package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_POST_ID = 8
private const val OFF_USER_ID = 16
private const val OFF_BODY_ID = 24
private const val OFF_PAD = 32

const val CHAT_LIST_POST_REPLY_STRIDE = 64

@JvmInline
value class ChatListPostReplyRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / CHAT_LIST_POST_REPLY_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * CHAT_LIST_POST_REPLY_STRIDE
    }

    fun id(index: Int = 0): ULong = bytes.readLongLe(offsetOf(index, OFF_ID)).toULong()

    fun postId(index: Int = 0): ULong = bytes.readLongLe(offsetOf(index, OFF_POST_ID)).toULong()

    fun userId(index: Int = 0): ULong = bytes.readLongLe(offsetOf(index, OFF_USER_ID)).toULong()

    fun bodyId(index: Int = 0): ULong = bytes.readLongLe(offsetOf(index, OFF_BODY_ID)).toULong()

    fun pad(index: Int = 0): Int = offsetOf(index, OFF_PAD)
}
