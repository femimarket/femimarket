package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_SERVICE_USER_ID = 0
private const val OFF_PAD = 8

const val CARE_LIST_SERVICE_USER_SHIFT_RECORD_STRIDE = 64

@JvmInline
value class CareListServiceUserShiftRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / CARE_LIST_SERVICE_USER_SHIFT_RECORD_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * CARE_LIST_SERVICE_USER_SHIFT_RECORD_STRIDE
    }

    fun serviceUserId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_SERVICE_USER_ID).toULong()

    fun pad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PAD

    fun write(
        index: Int = 0,
        baseOffset: Int = 0,
        serviceUserId: ULong = serviceUserId(index, baseOffset),
    ) {
        val offset = offsetOf(index, baseOffset)
        bytes.writeLongLe(offset + OFF_SERVICE_USER_ID, serviceUserId.toLong())
    }
}
