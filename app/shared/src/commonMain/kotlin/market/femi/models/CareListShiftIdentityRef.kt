package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_KIND = 8
private const val OFF_HEADER_PAD = 10
private const val OFF_USER_ID = 16
private const val OFF_PAD = 24

const val CARE_LIST_SHIFT_IDENTITY_STRIDE = 64

@JvmInline
value class CareListShiftIdentityRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / CARE_LIST_SHIFT_IDENTITY_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * CARE_LIST_SHIFT_IDENTITY_STRIDE
    }

    fun id(index: Int = 0): ULong = bytes.readLongLe(offsetOf(index, OFF_ID)).toULong()

    fun kind(index: Int = 0): UShort = bytes.readShortLe(offsetOf(index, OFF_KIND)).toUShort()

    fun headerPad(index: Int = 0): Int = offsetOf(index, OFF_HEADER_PAD)

    fun userId(index: Int = 0): ULong = bytes.readLongLe(offsetOf(index, OFF_USER_ID)).toULong()

    fun pad(index: Int = 0): Int = offsetOf(index, OFF_PAD)
}
