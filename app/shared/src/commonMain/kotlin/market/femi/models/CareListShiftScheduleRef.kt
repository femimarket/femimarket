package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_KIND = 8
private const val OFF_HEADER_PAD = 10
private const val OFF_SHIFT_ID = 16
private const val OFF_START_TIME = 24
private const val OFF_END_TIME = 26
private const val OFF_DURATION_MINS = 28
private const val OFF_EARLIEST_START = 30
private const val OFF_LATEST_START = 32
private const val OFF_IDEAL_START = 34
private const val OFF_PERMISSIONED_FROM = 36
private const val OFF_PERMISSIONED_TO = 38
private const val OFF_WEIGHT = 40
private const val OFF_MAX_LATE_MINS = 41
private const val OFF_MAX_EARLY_LEAVE_MIN = 42
private const val OFF_STAFFS_EARLY_LEAVE_COUNT = 43
private const val OFF_STAFFS_REQUIRED = 44
private const val OFF_AVAILABILITY = 45
private const val OFF_SHIFT_TYPE = 46
private const val OFF_GENDER = 47
private const val OFF_PAD = 48

const val CARE_LIST_SHIFT_SCHEDULE_STRIDE = 64

@JvmInline
value class CareListShiftScheduleRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / CARE_LIST_SHIFT_SCHEDULE_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * CARE_LIST_SHIFT_SCHEDULE_STRIDE
    }

    fun id(index: Int = 0): ULong = bytes.readLongLe(offsetOf(index, OFF_ID)).toULong()

    fun kind(index: Int = 0): UShort = bytes.readShortLe(offsetOf(index, OFF_KIND)).toUShort()

    fun headerPad(index: Int = 0): Int = offsetOf(index, OFF_HEADER_PAD)

    fun shiftId(index: Int = 0): ULong = bytes.readLongLe(offsetOf(index, OFF_SHIFT_ID)).toULong()

    fun startTime(index: Int = 0): UShort = bytes.readShortLe(offsetOf(index, OFF_START_TIME)).toUShort()

    fun endTime(index: Int = 0): UShort = bytes.readShortLe(offsetOf(index, OFF_END_TIME)).toUShort()

    fun durationMins(index: Int = 0): UShort = bytes.readShortLe(offsetOf(index, OFF_DURATION_MINS)).toUShort()

    fun earliestStart(index: Int = 0): UShort = bytes.readShortLe(offsetOf(index, OFF_EARLIEST_START)).toUShort()

    fun latestStart(index: Int = 0): UShort = bytes.readShortLe(offsetOf(index, OFF_LATEST_START)).toUShort()

    fun idealStart(index: Int = 0): UShort = bytes.readShortLe(offsetOf(index, OFF_IDEAL_START)).toUShort()

    fun permissionedFrom(index: Int = 0): UShort = bytes.readShortLe(offsetOf(index, OFF_PERMISSIONED_FROM)).toUShort()

    fun permissionedTo(index: Int = 0): UShort = bytes.readShortLe(offsetOf(index, OFF_PERMISSIONED_TO)).toUShort()

    fun weight(index: Int = 0): UByte = bytes[offsetOf(index, OFF_WEIGHT)].toUByte()

    fun maxLateMins(index: Int = 0): UByte = bytes[offsetOf(index, OFF_MAX_LATE_MINS)].toUByte()

    fun maxEarlyLeaveMin(index: Int = 0): UByte = bytes[offsetOf(index, OFF_MAX_EARLY_LEAVE_MIN)].toUByte()

    fun staffsEarlyLeaveCount(index: Int = 0): UByte = bytes[offsetOf(index, OFF_STAFFS_EARLY_LEAVE_COUNT)].toUByte()

    fun staffsRequired(index: Int = 0): UByte = bytes[offsetOf(index, OFF_STAFFS_REQUIRED)].toUByte()

    fun availability(index: Int = 0): UByte = bytes[offsetOf(index, OFF_AVAILABILITY)].toUByte()

    fun shiftType(index: Int = 0): UByte = bytes[offsetOf(index, OFF_SHIFT_TYPE)].toUByte()

    fun gender(index: Int = 0): UByte = bytes[offsetOf(index, OFF_GENDER)].toUByte()

    fun pad(index: Int = 0): Int = offsetOf(index, OFF_PAD)
}
