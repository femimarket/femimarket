package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_KIND = 8
private const val OFF_HEADER_PAD = 10
private const val OFF_USER_ID = 16
private const val OFF_BODY_ID = 24
private const val OFF_PAD = 32

const val CHAT_LIST_POST_STRIDE = 64

@JvmInline
value class ChatListPostRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / CHAT_LIST_POST_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * CHAT_LIST_POST_STRIDE
    }

    fun id(index: Int = 0): ULong = bytes.readLongLe(offsetOf(index, OFF_ID)).toULong()

    fun kind(index: Int = 0): UShort = bytes.readShortLe(offsetOf(index, OFF_KIND)).toUShort()

    fun headerPad(index: Int = 0): Int = offsetOf(index, OFF_HEADER_PAD)

    fun userId(index: Int = 0): ULong = bytes.readLongLe(offsetOf(index, OFF_USER_ID)).toULong()

    fun bodyId(index: Int = 0): ULong = bytes.readLongLe(offsetOf(index, OFF_BODY_ID)).toULong()

    fun pad(index: Int = 0): Int = offsetOf(index, OFF_PAD)

    fun write(
        index: Int = 0,
        id: ULong = id(index),
        kind: UShort = kind(index),
        userId: ULong = userId(index),
        bodyId: ULong = bodyId(index),
    ) {
        bytes.writeLongLe(offsetOf(index, OFF_ID), id.toLong())
        bytes.writeShortLe(offsetOf(index, OFF_KIND), kind.toShort())
        bytes.writeLongLe(offsetOf(index, OFF_USER_ID), userId.toLong())
        bytes.writeLongLe(offsetOf(index, OFF_BODY_ID), bodyId.toLong())
    }
}
