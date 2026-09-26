package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_KIND = 8
private const val OFF_HEADER_PAD = 10
private const val OFF_USER_ID = 16
private const val OFF_PASSWORD = 24
private const val OFF_PAD = 56

private const val LEN_PASSWORD = 32

const val USER_LIST_CRED_STRIDE = 64

@JvmInline
value class UserListCredRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / USER_LIST_CRED_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * USER_LIST_CRED_STRIDE
    }

    fun id(index: Int = 0): ULong = bytes.readLongLe(offsetOf(index, OFF_ID)).toULong()

    fun kind(index: Int = 0): UShort = bytes.readShortLe(offsetOf(index, OFF_KIND)).toUShort()

    fun headerPad(index: Int = 0): Int = offsetOf(index, OFF_HEADER_PAD)

    fun userId(index: Int = 0): ULong = bytes.readLongLe(offsetOf(index, OFF_USER_ID)).toULong()

    fun password(index: Int = 0): String = bytes.text(offsetOf(index, OFF_PASSWORD), LEN_PASSWORD)

    fun pad(index: Int = 0): Int = offsetOf(index, OFF_PAD)

    fun write(
        index: Int = 0,
        id: ULong = id(index),
        kind: UShort = kind(index),
        userId: ULong = userId(index),
        password: String = password(index),
    ) {
        bytes.writeLongLe(offsetOf(index, OFF_ID), id.toLong())
        bytes.writeShortLe(offsetOf(index, OFF_KIND), kind.toShort())
        bytes.writeLongLe(offsetOf(index, OFF_USER_ID), userId.toLong())
        bytes.writeText(offsetOf(index, OFF_PASSWORD), LEN_PASSWORD, password)
    }
}
