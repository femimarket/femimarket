package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_USER_ID = 8
private const val OFF_BODY_ID = 16
private const val OFF_PAD = 24

const val CHAT_LIST_USER_POST_STRIDE = 64

@JvmInline
value class ChatListUserPostRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / CHAT_LIST_USER_POST_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * CHAT_LIST_USER_POST_STRIDE
    }

    fun id(index: Int = 0): ULong = bytes.readLongLe(offsetOf(index, OFF_ID)).toULong()

    fun userId(index: Int = 0): ULong = bytes.readLongLe(offsetOf(index, OFF_USER_ID)).toULong()

    fun bodyId(index: Int = 0): ULong = bytes.readLongLe(offsetOf(index, OFF_BODY_ID)).toULong()

    fun pad(index: Int = 0): Int = offsetOf(index, OFF_PAD)
}
