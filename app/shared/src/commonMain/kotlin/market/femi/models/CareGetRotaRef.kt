package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_USER_ID = 8
private const val OFF_ASSIGNED_TO_ID = 16
private const val OFF_SHIFT_ID = 24
private const val OFF_PAD = 32

const val CARE_GET_ROTA_RECORD_STRIDE = 64

@JvmInline
value class CareGetRotaRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / CARE_GET_ROTA_RECORD_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * CARE_GET_ROTA_RECORD_STRIDE
    }

    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()

    fun userId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_USER_ID).toULong()

    fun assignedToId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ASSIGNED_TO_ID).toULong()

    fun shiftId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_SHIFT_ID).toULong()

    fun pad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PAD

    fun write(
        index: Int = 0,
        baseOffset: Int = 0,
        id: ULong = id(index, baseOffset),
        userId: ULong = userId(index, baseOffset),
        assignedToId: ULong = assignedToId(index, baseOffset),
        shiftId: ULong = shiftId(index, baseOffset),
    ) {
        val offset = offsetOf(index, baseOffset)
        bytes.writeLongLe(offset + OFF_ID, id.toLong())
        bytes.writeLongLe(offset + OFF_USER_ID, userId.toLong())
        bytes.writeLongLe(offset + OFF_ASSIGNED_TO_ID, assignedToId.toLong())
        bytes.writeLongLe(offset + OFF_SHIFT_ID, shiftId.toLong())
    }
}
