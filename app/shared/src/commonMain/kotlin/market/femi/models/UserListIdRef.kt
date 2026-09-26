package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_KIND = 8
private const val OFF_HEADER_PAD = 10
private const val OFF_USER_TYPE = 16
private const val OFF_PAD = 17

const val USER_LIST_ID_STRIDE = 64

const val USER_LIST_ID_USER_TYPE_SERVICE_USER: UByte = 0u
const val USER_LIST_ID_USER_TYPE_STAFF: UByte = 1u
const val USER_LIST_ID_USER_TYPE_CANDIDATE: UByte = 2u
const val USER_LIST_ID_USER_TYPE_MANAGEMENT: UByte = 3u
const val USER_LIST_ID_USER_TYPE_COMPANY: UByte = 4u

@JvmInline
value class UserListIdRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / USER_LIST_ID_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * USER_LIST_ID_STRIDE
    }

    fun id(index: Int = 0): ULong = bytes.readLongLe(offsetOf(index, OFF_ID)).toULong()

    fun kind(index: Int = 0): UShort = bytes.readShortLe(offsetOf(index, OFF_KIND)).toUShort()

    fun headerPad(index: Int = 0): Int = offsetOf(index, OFF_HEADER_PAD)

    fun userType(index: Int = 0): UByte = bytes[offsetOf(index, OFF_USER_TYPE)].toUByte()

    fun pad(index: Int = 0): Int = offsetOf(index, OFF_PAD)
}
