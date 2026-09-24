package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_KIND = 8
private const val OFF_ROTA_ID = 16
private const val OFF_STAFF_ID = 24
private const val OFF_SHIFT_ID = 32
private const val OFF_START_TIME = 40
private const val OFF_END_TIME = 44
private const val OFF_STATUS = 48

const val CARE_LIST_ASSIGNED_TO_RECORD_STRIDE = 56

const val CARE_LIST_ASSIGNED_TO_STATUS_FALSE: UByte = 0u
const val CARE_LIST_ASSIGNED_TO_STATUS_TRUE: UByte = 1u

@JvmInline
value class CareListAssignedToRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / CARE_LIST_ASSIGNED_TO_RECORD_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * CARE_LIST_ASSIGNED_TO_RECORD_STRIDE
    }

    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()

    fun kind(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_KIND].toUByte()

    fun rotaId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ROTA_ID).toULong()

    fun staffId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_STAFF_ID).toULong()

    fun shiftId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_SHIFT_ID).toULong()

    fun startTime(index: Int = 0, baseOffset: Int = 0): UInt = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_START_TIME).toUInt()

    fun endTime(index: Int = 0, baseOffset: Int = 0): UInt = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_END_TIME).toUInt()

    fun status(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_STATUS].toUByte()

    fun write(
        index: Int = 0,
        baseOffset: Int = 0,
        id: ULong = id(index, baseOffset),
        rotaId: ULong = rotaId(index, baseOffset),
        staffId: ULong = staffId(index, baseOffset),
        shiftId: ULong = shiftId(index, baseOffset),
        startTime: UInt = startTime(index, baseOffset),
        endTime: UInt = endTime(index, baseOffset),
        status: UByte = status(index, baseOffset),
    ) {
        val offset = offsetOf(index, baseOffset)
        bytes.writeLongLe(offset + OFF_ID, id.toLong())
        bytes.writeLongLe(offset + OFF_ROTA_ID, rotaId.toLong())
        bytes.writeLongLe(offset + OFF_STAFF_ID, staffId.toLong())
        bytes.writeLongLe(offset + OFF_SHIFT_ID, shiftId.toLong())
        bytes.writeIntLe(offset + OFF_START_TIME, startTime.toInt())
        bytes.writeIntLe(offset + OFF_END_TIME, endTime.toInt())
        bytes[offset + OFF_STATUS] = status.toByte()
    }
}
