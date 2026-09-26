package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_KIND = 8
private const val OFF_HEADER_PAD = 10
private const val OFF_TEXT = 16
private const val OFF_PAD = 56

private const val LEN_TEXT = 40

const val CHAT_LIST_BODY_STRIDE = 64

@JvmInline
value class ChatListBodyRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / CHAT_LIST_BODY_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * CHAT_LIST_BODY_STRIDE
    }

    fun id(index: Int = 0): ULong = bytes.readLongLe(offsetOf(index, OFF_ID)).toULong()

    fun kind(index: Int = 0): UShort = bytes.readShortLe(offsetOf(index, OFF_KIND)).toUShort()

    fun headerPad(index: Int = 0): Int = offsetOf(index, OFF_HEADER_PAD)

    fun text(index: Int = 0): String = bytes.text(offsetOf(index, OFF_TEXT), LEN_TEXT)

    fun pad(index: Int = 0): Int = offsetOf(index, OFF_PAD)

    fun write(
        index: Int = 0,
        id: ULong = id(index),
        kind: UShort = kind(index),
        text: String = text(index),
    ) {
        bytes.writeLongLe(offsetOf(index, OFF_ID), id.toLong())
        bytes.writeShortLe(offsetOf(index, OFF_KIND), kind.toShort())
        bytes.writeText(offsetOf(index, OFF_TEXT), LEN_TEXT, text)
    }
}
