package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_KIND = 8
private const val OFF_PRESENCE_MASK = 16
private const val OFF_SERVICE_USER_ID = 24
private const val OFF_COMPANY_ID = 32
private const val OFF_AVAILABILITY = 40
private const val OFF_SHIFT_TYPE = 41
private const val OFF_EARLIEST_START = 44
private const val OFF_LATEST_START = 48
private const val OFF_IDEAL_START = 52
private const val OFF_PERMISSIONED_FROM = 56
private const val OFF_PERMISSIONED_TO = 60
private const val OFF_DURATION_MINS = 64
private const val OFF_MAX_LATE_MINS = 68
private const val OFF_START_TIME = 72
private const val OFF_END_TIME = 76
private const val OFF_WEIGHT = 80
private const val OFF_MAX_EARLY_LEAVE_MIN = 84
private const val OFF_STAFFS_EARLY_LEAVE_COUNT = 88
private const val OFF_GENDER = 92
private const val OFF_STAFF1_ID = 96
private const val OFF_STAFF2_ID = 104
private const val OFF_STAFFS_REQUIRED = 112
private const val OFF_STATUS = 116
private const val OFF_REASON = 117
private const val OFF_CREATED_BY = 152
private const val OFF_UPDATED_BY = 160
private const val OFF_CREATED_AT = 168
private const val OFF_UPDATED_AT = 176

private const val LEN_REASON = 32

private const val MASK_SHIFT_TYPE: ULong = 0x1u
private const val MASK_EARLIEST_START: ULong = 0x2u
private const val MASK_LATEST_START: ULong = 0x4u
private const val MASK_IDEAL_START: ULong = 0x8u
private const val MASK_PERMISSIONED_FROM: ULong = 0x10u
private const val MASK_PERMISSIONED_TO: ULong = 0x20u
private const val MASK_DURATION_MINS: ULong = 0x40u
private const val MASK_MAX_LATE_MINS: ULong = 0x80u
private const val MASK_START_TIME: ULong = 0x100u
private const val MASK_END_TIME: ULong = 0x200u
private const val MASK_GENDER: ULong = 0x400u
private const val MASK_STAFF1_ID: ULong = 0x800u
private const val MASK_STAFF2_ID: ULong = 0x1000u

const val CARE_LIST_SHIFT_RECORD_STRIDE = 184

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

const val CARE_LIST_SHIFT_STATUS_FALSE: UByte = 0u
const val CARE_LIST_SHIFT_STATUS_TRUE: UByte = 1u

@JvmInline
value class CareListShiftRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / CARE_LIST_SHIFT_RECORD_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * CARE_LIST_SHIFT_RECORD_STRIDE
    }

    private fun presenceMask(index: Int, baseOffset: Int): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_PRESENCE_MASK).toULong()

    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()

    fun kind(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_KIND].toUByte()

    fun serviceUserId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_SERVICE_USER_ID).toULong()

    fun companyId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_COMPANY_ID).toULong()

    fun availability(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_AVAILABILITY].toUByte()

    fun shiftType(index: Int = 0, baseOffset: Int = 0): UByte? =
        if ((presenceMask(index, baseOffset) and MASK_SHIFT_TYPE) != 0UL) bytes[offsetOf(index, baseOffset) + OFF_SHIFT_TYPE].toUByte() else null

    fun earliestStart(index: Int = 0, baseOffset: Int = 0): UInt? =
        if ((presenceMask(index, baseOffset) and MASK_EARLIEST_START) != 0UL) bytes.readIntLe(offsetOf(index, baseOffset) + OFF_EARLIEST_START).toUInt() else null

    fun latestStart(index: Int = 0, baseOffset: Int = 0): UInt? =
        if ((presenceMask(index, baseOffset) and MASK_LATEST_START) != 0UL) bytes.readIntLe(offsetOf(index, baseOffset) + OFF_LATEST_START).toUInt() else null

    fun idealStart(index: Int = 0, baseOffset: Int = 0): UInt? =
        if ((presenceMask(index, baseOffset) and MASK_IDEAL_START) != 0UL) bytes.readIntLe(offsetOf(index, baseOffset) + OFF_IDEAL_START).toUInt() else null

    fun permissionedFrom(index: Int = 0, baseOffset: Int = 0): UInt? =
        if ((presenceMask(index, baseOffset) and MASK_PERMISSIONED_FROM) != 0UL) bytes.readIntLe(offsetOf(index, baseOffset) + OFF_PERMISSIONED_FROM).toUInt() else null

    fun permissionedTo(index: Int = 0, baseOffset: Int = 0): UInt? =
        if ((presenceMask(index, baseOffset) and MASK_PERMISSIONED_TO) != 0UL) bytes.readIntLe(offsetOf(index, baseOffset) + OFF_PERMISSIONED_TO).toUInt() else null

    fun durationMins(index: Int = 0, baseOffset: Int = 0): Int? =
        if ((presenceMask(index, baseOffset) and MASK_DURATION_MINS) != 0UL) bytes.readIntLe(offsetOf(index, baseOffset) + OFF_DURATION_MINS) else null

    fun maxLateMins(index: Int = 0, baseOffset: Int = 0): Int? =
        if ((presenceMask(index, baseOffset) and MASK_MAX_LATE_MINS) != 0UL) bytes.readIntLe(offsetOf(index, baseOffset) + OFF_MAX_LATE_MINS) else null

    fun startTime(index: Int = 0, baseOffset: Int = 0): UInt? =
        if ((presenceMask(index, baseOffset) and MASK_START_TIME) != 0UL) bytes.readIntLe(offsetOf(index, baseOffset) + OFF_START_TIME).toUInt() else null

    fun endTime(index: Int = 0, baseOffset: Int = 0): UInt? =
        if ((presenceMask(index, baseOffset) and MASK_END_TIME) != 0UL) bytes.readIntLe(offsetOf(index, baseOffset) + OFF_END_TIME).toUInt() else null

    fun weight(index: Int = 0, baseOffset: Int = 0): Int = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_WEIGHT)

    fun maxEarlyLeaveMin(index: Int = 0, baseOffset: Int = 0): Int = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_MAX_EARLY_LEAVE_MIN)

    fun staffsEarlyLeaveCount(index: Int = 0, baseOffset: Int = 0): Int = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_STAFFS_EARLY_LEAVE_COUNT)

    fun gender(index: Int = 0, baseOffset: Int = 0): UByte? =
        if ((presenceMask(index, baseOffset) and MASK_GENDER) != 0UL) bytes[offsetOf(index, baseOffset) + OFF_GENDER].toUByte() else null

    fun staff1Id(index: Int = 0, baseOffset: Int = 0): ULong? =
        if ((presenceMask(index, baseOffset) and MASK_STAFF1_ID) != 0UL) bytes.readLongLe(offsetOf(index, baseOffset) + OFF_STAFF1_ID).toULong() else null

    fun staff2Id(index: Int = 0, baseOffset: Int = 0): ULong? =
        if ((presenceMask(index, baseOffset) and MASK_STAFF2_ID) != 0UL) bytes.readLongLe(offsetOf(index, baseOffset) + OFF_STAFF2_ID).toULong() else null

    fun staffsRequired(index: Int = 0, baseOffset: Int = 0): Int = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_STAFFS_REQUIRED)

    fun status(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_STATUS].toUByte()

    fun reason(index: Int = 0, baseOffset: Int = 0): String = bytes.text(offsetOf(index, baseOffset) + OFF_REASON, LEN_REASON)

    fun createdBy(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_CREATED_BY).toULong()

    fun updatedBy(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_UPDATED_BY).toULong()

    fun createdAt(index: Int = 0, baseOffset: Int = 0): Long = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_CREATED_AT)

    fun updatedAt(index: Int = 0, baseOffset: Int = 0): Long = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_UPDATED_AT)

    fun write(
        index: Int = 0,
        baseOffset: Int = 0,
        id: ULong = id(index, baseOffset),
        serviceUserId: ULong = serviceUserId(index, baseOffset),
        companyId: ULong = companyId(index, baseOffset),
        availability: UByte = availability(index, baseOffset),
        shiftType: UByte? = shiftType(index, baseOffset),
        earliestStart: UInt? = earliestStart(index, baseOffset),
        latestStart: UInt? = latestStart(index, baseOffset),
        idealStart: UInt? = idealStart(index, baseOffset),
        permissionedFrom: UInt? = permissionedFrom(index, baseOffset),
        permissionedTo: UInt? = permissionedTo(index, baseOffset),
        durationMins: Int? = durationMins(index, baseOffset),
        maxLateMins: Int? = maxLateMins(index, baseOffset),
        startTime: UInt? = startTime(index, baseOffset),
        endTime: UInt? = endTime(index, baseOffset),
        weight: Int = weight(index, baseOffset),
        maxEarlyLeaveMin: Int = maxEarlyLeaveMin(index, baseOffset),
        staffsEarlyLeaveCount: Int = staffsEarlyLeaveCount(index, baseOffset),
        gender: UByte? = gender(index, baseOffset),
        staff1Id: ULong? = staff1Id(index, baseOffset),
        staff2Id: ULong? = staff2Id(index, baseOffset),
        staffsRequired: Int = staffsRequired(index, baseOffset),
        status: UByte = status(index, baseOffset),
        reason: String = reason(index, baseOffset),
        createdBy: ULong = createdBy(index, baseOffset),
        updatedBy: ULong = updatedBy(index, baseOffset),
        createdAt: Long = createdAt(index, baseOffset),
        updatedAt: Long = updatedAt(index, baseOffset),
    ) {
        val offset = offsetOf(index, baseOffset)
        var newMask = 0UL
        if (shiftType != null) newMask = newMask or MASK_SHIFT_TYPE
        if (earliestStart != null) newMask = newMask or MASK_EARLIEST_START
        if (latestStart != null) newMask = newMask or MASK_LATEST_START
        if (idealStart != null) newMask = newMask or MASK_IDEAL_START
        if (permissionedFrom != null) newMask = newMask or MASK_PERMISSIONED_FROM
        if (permissionedTo != null) newMask = newMask or MASK_PERMISSIONED_TO
        if (durationMins != null) newMask = newMask or MASK_DURATION_MINS
        if (maxLateMins != null) newMask = newMask or MASK_MAX_LATE_MINS
        if (startTime != null) newMask = newMask or MASK_START_TIME
        if (endTime != null) newMask = newMask or MASK_END_TIME
        if (gender != null) newMask = newMask or MASK_GENDER
        if (staff1Id != null) newMask = newMask or MASK_STAFF1_ID
        if (staff2Id != null) newMask = newMask or MASK_STAFF2_ID
        bytes.writeLongLe(offset + OFF_ID, id.toLong())
        bytes.writeLongLe(offset + OFF_PRESENCE_MASK, newMask.toLong())
        bytes.writeLongLe(offset + OFF_SERVICE_USER_ID, serviceUserId.toLong())
        bytes.writeLongLe(offset + OFF_COMPANY_ID, companyId.toLong())
        bytes[offset + OFF_AVAILABILITY] = availability.toByte()
        bytes[offset + OFF_SHIFT_TYPE] = (shiftType ?: 0u).toByte()
        bytes.writeIntLe(offset + OFF_EARLIEST_START, (earliestStart ?: 0u).toInt())
        bytes.writeIntLe(offset + OFF_LATEST_START, (latestStart ?: 0u).toInt())
        bytes.writeIntLe(offset + OFF_IDEAL_START, (idealStart ?: 0u).toInt())
        bytes.writeIntLe(offset + OFF_PERMISSIONED_FROM, (permissionedFrom ?: 0u).toInt())
        bytes.writeIntLe(offset + OFF_PERMISSIONED_TO, (permissionedTo ?: 0u).toInt())
        bytes.writeIntLe(offset + OFF_DURATION_MINS, durationMins ?: 0)
        bytes.writeIntLe(offset + OFF_MAX_LATE_MINS, maxLateMins ?: 0)
        bytes.writeIntLe(offset + OFF_START_TIME, (startTime ?: 0u).toInt())
        bytes.writeIntLe(offset + OFF_END_TIME, (endTime ?: 0u).toInt())
        bytes.writeIntLe(offset + OFF_WEIGHT, weight)
        bytes.writeIntLe(offset + OFF_MAX_EARLY_LEAVE_MIN, maxEarlyLeaveMin)
        bytes.writeIntLe(offset + OFF_STAFFS_EARLY_LEAVE_COUNT, staffsEarlyLeaveCount)
        bytes[offset + OFF_GENDER] = (gender ?: 0u).toByte()
        bytes.writeLongLe(offset + OFF_STAFF1_ID, (staff1Id ?: 0uL).toLong())
        bytes.writeLongLe(offset + OFF_STAFF2_ID, (staff2Id ?: 0uL).toLong())
        bytes.writeIntLe(offset + OFF_STAFFS_REQUIRED, staffsRequired)
        bytes[offset + OFF_STATUS] = status.toByte()
        bytes.writeText(offset + OFF_REASON, LEN_REASON, reason)
        bytes.writeLongLe(offset + OFF_CREATED_BY, createdBy.toLong())
        bytes.writeLongLe(offset + OFF_UPDATED_BY, updatedBy.toLong())
        bytes.writeLongLe(offset + OFF_CREATED_AT, createdAt)
        bytes.writeLongLe(offset + OFF_UPDATED_AT, updatedAt)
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

fun CareListShiftRef.availabilityLabel(index: Int = 0, baseOffset: Int = 0): String = when (availability(index, baseOffset).toInt()) {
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
    else -> error("availability ${availability(index, baseOffset).toInt()}")
}
