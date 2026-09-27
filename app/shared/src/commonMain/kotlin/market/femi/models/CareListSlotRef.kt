package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_KIND = 8
private const val OFF_HEADER_PAD = 10
private const val OFF_USER_ID = 16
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

const val CARE_LIST_SHIFT_RECORD_STRIDE = 64

const val CARE_LIST_SHIFT_OP_NONE: UByte = 0u
const val CARE_LIST_SHIFT_OP_EQ: UByte = 1u
const val CARE_LIST_SHIFT_OP_GT: UByte = 2u
const val CARE_LIST_SHIFT_OP_GTE: UByte = 3u
const val CARE_LIST_SHIFT_OP_LT: UByte = 4u
const val CARE_LIST_SHIFT_OP_LTE: UByte = 5u

const val CARE_LIST_SHIFT_FIELD_ID: UInt = 0u
const val CARE_LIST_SHIFT_FIELD_USER_ID: UInt = 1u
const val CARE_LIST_SHIFT_FIELD_START_TIME: UInt = 2u
const val CARE_LIST_SHIFT_FIELD_END_TIME: UInt = 3u
const val CARE_LIST_SHIFT_FIELD_DURATION_MINS: UInt = 4u
const val CARE_LIST_SHIFT_FIELD_EARLIEST_START: UInt = 5u
const val CARE_LIST_SHIFT_FIELD_LATEST_START: UInt = 6u
const val CARE_LIST_SHIFT_FIELD_IDEAL_START: UInt = 7u
const val CARE_LIST_SHIFT_FIELD_PERMISSIONED_FROM: UInt = 8u
const val CARE_LIST_SHIFT_FIELD_PERMISSIONED_TO: UInt = 9u
const val CARE_LIST_SHIFT_FIELD_WEIGHT: UInt = 10u
const val CARE_LIST_SHIFT_FIELD_MAX_LATE_MINS: UInt = 11u
const val CARE_LIST_SHIFT_FIELD_MAX_EARLY_LEAVE_MIN: UInt = 12u
const val CARE_LIST_SHIFT_FIELD_STAFFS_EARLY_LEAVE_COUNT: UInt = 13u
const val CARE_LIST_SHIFT_FIELD_STAFFS_REQUIRED: UInt = 14u
const val CARE_LIST_SHIFT_FIELD_AVAILABILITY: UInt = 15u
const val CARE_LIST_SHIFT_FIELD_SHIFT_TYPE: UInt = 16u
const val CARE_LIST_SHIFT_FIELD_GENDER: UInt = 17u


const val CARE_LIST_SHIFT_AVAILABILITY_NOT_AVAILABLE: UByte = 35u
const val CARE_LIST_SHIFT_MASK_AVAILABILITY_NOT_AVAILABLE: UByte = 0x80u

const val CARE_LIST_SHIFT_TYPE_BREAKFAST30: UByte = 0u
const val CARE_LIST_SHIFT_TYPE_BREAKFAST45: UByte = 1u
const val CARE_LIST_SHIFT_TYPE_BREAKFAST60: UByte = 2u
const val CARE_LIST_SHIFT_TYPE_LUNCH30: UByte = 3u
const val CARE_LIST_SHIFT_TYPE_LUNCH45: UByte = 4u
const val CARE_LIST_SHIFT_TYPE_LUNCH60: UByte = 5u
const val CARE_LIST_SHIFT_TYPE_TEA30: UByte = 6u
const val CARE_LIST_SHIFT_TYPE_TEA45: UByte = 7u
const val CARE_LIST_SHIFT_TYPE_TEA60: UByte = 8u
const val CARE_LIST_SHIFT_TYPE_BEDTIME30: UByte = 9u
const val CARE_LIST_SHIFT_TYPE_BEDTIME45: UByte = 10u
const val CARE_LIST_SHIFT_TYPE_BEDTIME60: UByte = 11u
const val CARE_LIST_SHIFT_TYPE_LONG_HOURS: UByte = 12u
const val CARE_LIST_SHIFT_TYPE_WAKING_NIGHT: UByte = 13u
const val CARE_LIST_SHIFT_TYPE_LIVE_IN: UByte = 14u

const val CARE_LIST_SHIFT_GENDER_FEMALE: UByte = 0u
const val CARE_LIST_SHIFT_GENDER_MALE: UByte = 1u

@JvmInline
value class CareListShiftRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / CARE_LIST_SHIFT_RECORD_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * CARE_LIST_SHIFT_RECORD_STRIDE
    }

    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()

    fun kind(index: Int = 0, baseOffset: Int = 0): UShort = bytes.readShortLe(offsetOf(index, baseOffset) + OFF_KIND).toUShort()

    fun headerPad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_HEADER_PAD

    fun userId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_USER_ID).toULong()

    fun startTime(index: Int = 0, baseOffset: Int = 0): UShort = bytes.readShortLe(offsetOf(index, baseOffset) + OFF_START_TIME).toUShort()

    fun endTime(index: Int = 0, baseOffset: Int = 0): UShort = bytes.readShortLe(offsetOf(index, baseOffset) + OFF_END_TIME).toUShort()

    fun durationMins(index: Int = 0, baseOffset: Int = 0): UShort = bytes.readShortLe(offsetOf(index, baseOffset) + OFF_DURATION_MINS).toUShort()

    fun earliestStart(index: Int = 0, baseOffset: Int = 0): UShort = bytes.readShortLe(offsetOf(index, baseOffset) + OFF_EARLIEST_START).toUShort()

    fun latestStart(index: Int = 0, baseOffset: Int = 0): UShort = bytes.readShortLe(offsetOf(index, baseOffset) + OFF_LATEST_START).toUShort()

    fun idealStart(index: Int = 0, baseOffset: Int = 0): UShort = bytes.readShortLe(offsetOf(index, baseOffset) + OFF_IDEAL_START).toUShort()

    fun permissionedFrom(index: Int = 0, baseOffset: Int = 0): UShort = bytes.readShortLe(offsetOf(index, baseOffset) + OFF_PERMISSIONED_FROM).toUShort()

    fun permissionedTo(index: Int = 0, baseOffset: Int = 0): UShort = bytes.readShortLe(offsetOf(index, baseOffset) + OFF_PERMISSIONED_TO).toUShort()

    fun weight(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_WEIGHT].toUByte()

    fun maxLateMins(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_MAX_LATE_MINS].toUByte()

    fun maxEarlyLeaveMin(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_MAX_EARLY_LEAVE_MIN].toUByte()

    fun staffsEarlyLeaveCount(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_STAFFS_EARLY_LEAVE_COUNT].toUByte()

    fun staffsRequired(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_STAFFS_REQUIRED].toUByte()

    fun availability(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_AVAILABILITY].toUByte()

    fun shiftType(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_SHIFT_TYPE].toUByte()

    fun gender(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_GENDER].toUByte()

    fun pad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PAD

    fun write(
        index: Int = 0,
        baseOffset: Int = 0,
        id: ULong = id(index, baseOffset),
        kind: UShort = kind(index, baseOffset),
        userId: ULong = userId(index, baseOffset),
        startTime: UShort = startTime(index, baseOffset),
        endTime: UShort = endTime(index, baseOffset),
        durationMins: UShort = durationMins(index, baseOffset),
        earliestStart: UShort = earliestStart(index, baseOffset),
        latestStart: UShort = latestStart(index, baseOffset),
        idealStart: UShort = idealStart(index, baseOffset),
        permissionedFrom: UShort = permissionedFrom(index, baseOffset),
        permissionedTo: UShort = permissionedTo(index, baseOffset),
        weight: UByte = weight(index, baseOffset),
        maxLateMins: UByte = maxLateMins(index, baseOffset),
        maxEarlyLeaveMin: UByte = maxEarlyLeaveMin(index, baseOffset),
        staffsEarlyLeaveCount: UByte = staffsEarlyLeaveCount(index, baseOffset),
        staffsRequired: UByte = staffsRequired(index, baseOffset),
        availability: UByte = availability(index, baseOffset),
        shiftType: UByte = shiftType(index, baseOffset),
        gender: UByte = gender(index, baseOffset),
    ) {
        val offset = offsetOf(index, baseOffset)
        bytes.writeLongLe(offset + OFF_ID, id.toLong())
        bytes.writeShortLe(offset + OFF_KIND, kind.toShort())
        bytes.writeLongLe(offset + OFF_USER_ID, userId.toLong())
        bytes.writeShortLe(offset + OFF_START_TIME, startTime.toShort())
        bytes.writeShortLe(offset + OFF_END_TIME, endTime.toShort())
        bytes.writeShortLe(offset + OFF_DURATION_MINS, durationMins.toShort())
        bytes.writeShortLe(offset + OFF_EARLIEST_START, earliestStart.toShort())
        bytes.writeShortLe(offset + OFF_LATEST_START, latestStart.toShort())
        bytes.writeShortLe(offset + OFF_IDEAL_START, idealStart.toShort())
        bytes.writeShortLe(offset + OFF_PERMISSIONED_FROM, permissionedFrom.toShort())
        bytes.writeShortLe(offset + OFF_PERMISSIONED_TO, permissionedTo.toShort())
        bytes[offset + OFF_WEIGHT] = weight.toByte()
        bytes[offset + OFF_MAX_LATE_MINS] = maxLateMins.toByte()
        bytes[offset + OFF_MAX_EARLY_LEAVE_MIN] = maxEarlyLeaveMin.toByte()
        bytes[offset + OFF_STAFFS_EARLY_LEAVE_COUNT] = staffsEarlyLeaveCount.toByte()
        bytes[offset + OFF_STAFFS_REQUIRED] = staffsRequired.toByte()
        bytes[offset + OFF_AVAILABILITY] = availability.toByte()
        bytes[offset + OFF_SHIFT_TYPE] = shiftType.toByte()
        bytes[offset + OFF_GENDER] = gender.toByte()
    }
}

fun shiftTypeLabel(shiftType: UByte): String = when (shiftType) {
    CARE_LIST_SHIFT_TYPE_BREAKFAST30 -> "Breakfast30"
    CARE_LIST_SHIFT_TYPE_BREAKFAST45 -> "Breakfast45"
    CARE_LIST_SHIFT_TYPE_BREAKFAST60 -> "Breakfast60"
    CARE_LIST_SHIFT_TYPE_LUNCH30 -> "Lunch30"
    CARE_LIST_SHIFT_TYPE_LUNCH45 -> "Lunch45"
    CARE_LIST_SHIFT_TYPE_LUNCH60 -> "Lunch60"
    CARE_LIST_SHIFT_TYPE_TEA30 -> "Tea30"
    CARE_LIST_SHIFT_TYPE_TEA45 -> "Tea45"
    CARE_LIST_SHIFT_TYPE_TEA60 -> "Tea60"
    CARE_LIST_SHIFT_TYPE_BEDTIME30 -> "Bedtime30"
    CARE_LIST_SHIFT_TYPE_BEDTIME45 -> "Bedtime45"
    CARE_LIST_SHIFT_TYPE_BEDTIME60 -> "Bedtime60"
    CARE_LIST_SHIFT_TYPE_LONG_HOURS -> "LongHours"
    CARE_LIST_SHIFT_TYPE_WAKING_NIGHT -> "WakingNight"
    CARE_LIST_SHIFT_TYPE_LIVE_IN -> "LiveIn"
    else -> ""
}

fun genderLabel(gender: UByte): String = when (gender) {
    CARE_LIST_SHIFT_GENDER_FEMALE -> "Female"
    CARE_LIST_SHIFT_GENDER_MALE -> "Male"
    else -> ""
}

fun CareListShiftRef.availabilityLabel(index: Int = 0, baseOffset: Int = 0): String = when ((availability(index, baseOffset) and CARE_LIST_SHIFT_MASK_AVAILABILITY_NOT_AVAILABLE.inv()).toInt()) {
    0 -> "MondayMorning"
    1 -> "MondayLunch"
    2 -> "MondayTea"
    3 -> "MondayEvening"
    4 -> "MondayNight"
    5 -> "TuesdayMorning"
    6 -> "TuesdayLunch"
    7 -> "TuesdayTea"
    8 -> "TuesdayEvening"
    9 -> "TuesdayNight"
    10 -> "WednesdayMorning"
    11 -> "WednesdayLunch"
    12 -> "WednesdayTea"
    13 -> "WednesdayEvening"
    14 -> "WednesdayNight"
    15 -> "ThursdayMorning"
    16 -> "ThursdayLunch"
    17 -> "ThursdayTea"
    18 -> "ThursdayEvening"
    19 -> "ThursdayNight"
    20 -> "FridayMorning"
    21 -> "FridayLunch"
    22 -> "FridayTea"
    23 -> "FridayEvening"
    24 -> "FridayNight"
    25 -> "SaturdayMorning"
    26 -> "SaturdayLunch"
    27 -> "SaturdayTea"
    28 -> "SaturdayEvening"
    29 -> "SaturdayNight"
    30 -> "SundayMorning"
    31 -> "SundayLunch"
    32 -> "SundayTea"
    33 -> "SundayEvening"
    34 -> "SundayNight"
    35 -> "NotAvailable"
    else -> error("availability ${availability(index, baseOffset).toInt()}")
}

fun dayLabel(availability: UByte): String = when (availability.toInt() / 5) {
    0 -> "Monday"
    1 -> "Tuesday"
    2 -> "Wednesday"
    3 -> "Thursday"
    4 -> "Friday"
    5 -> "Saturday"
    6 -> "Sunday"
    else -> ""
}

fun mealLabel(availability: UByte): String = when (availability.toInt() % 5) {
    0 -> "morning"
    1 -> "lunch"
    2 -> "tea"
    3 -> "evening"
    4 -> "night"
    else -> ""
}
