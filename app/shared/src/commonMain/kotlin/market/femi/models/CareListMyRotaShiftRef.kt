package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_SERVICE_USER_ID = 8
private const val OFF_PARENT_ID = 16
private const val OFF_STAFF1_ID = 24
private const val OFF_STAFF2_ID = 32
private const val OFF_SHIFT_ID = 40
private const val OFF_PAD = 48

const val CARE_LIST_MY_ROTA_SHIFT_RECORD_STRIDE = 64

@JvmInline
value class CareListMyRotaShiftRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / CARE_LIST_MY_ROTA_SHIFT_RECORD_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * CARE_LIST_MY_ROTA_SHIFT_RECORD_STRIDE
    }

    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()

    fun serviceUserId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_SERVICE_USER_ID).toULong()

    fun parentId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_PARENT_ID).toULong()

    fun staff1Id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_STAFF1_ID).toULong()

    fun staff2Id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_STAFF2_ID).toULong()

    fun shiftId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_SHIFT_ID).toULong()

    fun pad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PAD
}
