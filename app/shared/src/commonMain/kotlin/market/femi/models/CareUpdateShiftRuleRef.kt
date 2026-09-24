package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_PRESENCE_MASK = 8
private const val OFF_STATUS = 16
private const val OFF_SHIFT_TYPE = 17
private const val OFF_EARLIEST_START = 20
private const val OFF_LATEST_START = 24
private const val OFF_IDEAL_START = 28
private const val OFF_PERMISSIONED_FROM = 32
private const val OFF_PERMISSIONED_TO = 36
private const val OFF_DURATION_MINS = 40
private const val OFF_MAX_LATE_MINS = 44
private const val OFF_WEIGHT = 48
private const val OFF_MAX_EARLY_LEAVE_MIN = 52
private const val OFF_STAFFS_EARLY_LEAVE_COUNT = 56
private const val OFF_GENDER = 60
private const val OFF_STAFFS_REQUIRED = 64
private const val OFF_REASON = 68

private const val LEN_REASON = 32

private const val MASK_SHIFT_TYPE: ULong = 0x1u
private const val MASK_EARLIEST_START: ULong = 0x2u
private const val MASK_LATEST_START: ULong = 0x4u
private const val MASK_IDEAL_START: ULong = 0x8u
private const val MASK_PERMISSIONED_FROM: ULong = 0x10u
private const val MASK_PERMISSIONED_TO: ULong = 0x20u
private const val MASK_DURATION_MINS: ULong = 0x40u
private const val MASK_MAX_LATE_MINS: ULong = 0x80u
private const val MASK_GENDER: ULong = 0x400u

const val CARE_UPDATE_SHIFT_RULE_STRIDE = 104

@JvmInline
value class CareUpdateShiftRuleRef(val bytes: ByteArray) {

    companion object {
        operator fun invoke(): CareUpdateShiftRuleRef = CareUpdateShiftRuleRef(ByteArray(CARE_UPDATE_SHIFT_RULE_STRIDE))
    }

    private val presenceMask: ULong get() = bytes.readLongLe(OFF_PRESENCE_MASK).toULong()

    val id: ULong get() = bytes.readLongLe(OFF_ID).toULong()

    val status: UByte get() = bytes[OFF_STATUS].toUByte()

    val shiftType: UByte? get() = if ((presenceMask and MASK_SHIFT_TYPE) != 0UL) bytes[OFF_SHIFT_TYPE].toUByte() else null

    val earliestStart: UInt? get() = if ((presenceMask and MASK_EARLIEST_START) != 0UL) bytes.readIntLe(OFF_EARLIEST_START).toUInt() else null

    val latestStart: UInt? get() = if ((presenceMask and MASK_LATEST_START) != 0UL) bytes.readIntLe(OFF_LATEST_START).toUInt() else null

    val idealStart: UInt? get() = if ((presenceMask and MASK_IDEAL_START) != 0UL) bytes.readIntLe(OFF_IDEAL_START).toUInt() else null

    val permissionedFrom: UInt? get() = if ((presenceMask and MASK_PERMISSIONED_FROM) != 0UL) bytes.readIntLe(OFF_PERMISSIONED_FROM).toUInt() else null

    val permissionedTo: UInt? get() = if ((presenceMask and MASK_PERMISSIONED_TO) != 0UL) bytes.readIntLe(OFF_PERMISSIONED_TO).toUInt() else null

    val durationMins: Int? get() = if ((presenceMask and MASK_DURATION_MINS) != 0UL) bytes.readIntLe(OFF_DURATION_MINS) else null

    val maxLateMins: Int? get() = if ((presenceMask and MASK_MAX_LATE_MINS) != 0UL) bytes.readIntLe(OFF_MAX_LATE_MINS) else null

    val weight: Int get() = bytes.readIntLe(OFF_WEIGHT)

    val maxEarlyLeaveMin: Int get() = bytes.readIntLe(OFF_MAX_EARLY_LEAVE_MIN)

    val staffsEarlyLeaveCount: Int get() = bytes.readIntLe(OFF_STAFFS_EARLY_LEAVE_COUNT)

    val gender: UByte? get() = if ((presenceMask and MASK_GENDER) != 0UL) bytes[OFF_GENDER].toUByte() else null

    val staffsRequired: Int get() = bytes.readIntLe(OFF_STAFFS_REQUIRED)

    val reason: String get() = bytes.text(OFF_REASON, LEN_REASON)

    fun populate(
        id: ULong,
        status: UByte,
        shiftType: UByte?,
        earliestStart: UInt?,
        latestStart: UInt?,
        idealStart: UInt?,
        permissionedFrom: UInt?,
        permissionedTo: UInt?,
        durationMins: Int?,
        maxLateMins: Int?,
        weight: Int,
        maxEarlyLeaveMin: Int,
        staffsEarlyLeaveCount: Int,
        gender: UByte?,
        staffsRequired: Int,
        reason: String,
    ) {
        var newMask = 0UL
        if (shiftType != null) newMask = newMask or MASK_SHIFT_TYPE
        if (earliestStart != null) newMask = newMask or MASK_EARLIEST_START
        if (latestStart != null) newMask = newMask or MASK_LATEST_START
        if (idealStart != null) newMask = newMask or MASK_IDEAL_START
        if (permissionedFrom != null) newMask = newMask or MASK_PERMISSIONED_FROM
        if (permissionedTo != null) newMask = newMask or MASK_PERMISSIONED_TO
        if (durationMins != null) newMask = newMask or MASK_DURATION_MINS
        if (maxLateMins != null) newMask = newMask or MASK_MAX_LATE_MINS
        if (gender != null) newMask = newMask or MASK_GENDER
        bytes.writeLongLe(OFF_ID, id.toLong())
        bytes.writeLongLe(OFF_PRESENCE_MASK, newMask.toLong())
        bytes[OFF_STATUS] = status.toByte()
        bytes[OFF_SHIFT_TYPE] = (shiftType ?: 0u).toByte()
        bytes.writeIntLe(OFF_EARLIEST_START, (earliestStart ?: 0u).toInt())
        bytes.writeIntLe(OFF_LATEST_START, (latestStart ?: 0u).toInt())
        bytes.writeIntLe(OFF_IDEAL_START, (idealStart ?: 0u).toInt())
        bytes.writeIntLe(OFF_PERMISSIONED_FROM, (permissionedFrom ?: 0u).toInt())
        bytes.writeIntLe(OFF_PERMISSIONED_TO, (permissionedTo ?: 0u).toInt())
        bytes.writeIntLe(OFF_DURATION_MINS, durationMins ?: 0)
        bytes.writeIntLe(OFF_MAX_LATE_MINS, maxLateMins ?: 0)
        bytes.writeIntLe(OFF_WEIGHT, weight)
        bytes.writeIntLe(OFF_MAX_EARLY_LEAVE_MIN, maxEarlyLeaveMin)
        bytes.writeIntLe(OFF_STAFFS_EARLY_LEAVE_COUNT, staffsEarlyLeaveCount)
        bytes[OFF_GENDER] = (gender ?: 0u).toByte()
        bytes.writeIntLe(OFF_STAFFS_REQUIRED, staffsRequired)
        bytes.writeText(OFF_REASON, LEN_REASON, reason)
    }
}
