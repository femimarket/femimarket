package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_EARLIEST_START = 8
private const val OFF_LATEST_START = 10
private const val OFF_IDEAL_START = 12
private const val OFF_PERMISSIONED_FROM = 14
private const val OFF_PERMISSIONED_TO = 16
private const val OFF_DURATION_MINS = 18
private const val OFF_MAX_LATE_MINS = 20
private const val OFF_WEIGHT = 21
private const val OFF_MAX_EARLY_LEAVE_MIN = 22
private const val OFF_STAFFS_EARLY_LEAVE_COUNT = 23
private const val OFF_STAFFS_REQUIRED = 24
private const val OFF_AVAILABILITY = 25
private const val OFF_SHIFT_TYPE = 26
private const val OFF_GENDER = 27
private const val OFF_PAD = 28

const val CARE_UPDATE_SHIFT_RULE_STRIDE = 64

@JvmInline
value class CareUpdateShiftRuleRef(val bytes: ByteArray) {

    companion object {
        operator fun invoke(): CareUpdateShiftRuleRef = CareUpdateShiftRuleRef(ByteArray(CARE_UPDATE_SHIFT_RULE_STRIDE))
    }

    val id: ULong get() = bytes.readLongLe(OFF_ID).toULong()

    val earliestStart: UShort get() = bytes.readShortLe(OFF_EARLIEST_START).toUShort()

    val latestStart: UShort get() = bytes.readShortLe(OFF_LATEST_START).toUShort()

    val idealStart: UShort get() = bytes.readShortLe(OFF_IDEAL_START).toUShort()

    val permissionedFrom: UShort get() = bytes.readShortLe(OFF_PERMISSIONED_FROM).toUShort()

    val permissionedTo: UShort get() = bytes.readShortLe(OFF_PERMISSIONED_TO).toUShort()

    val durationMins: UShort get() = bytes.readShortLe(OFF_DURATION_MINS).toUShort()

    val maxLateMins: UByte get() = bytes[OFF_MAX_LATE_MINS].toUByte()

    val weight: UByte get() = bytes[OFF_WEIGHT].toUByte()

    val maxEarlyLeaveMin: UByte get() = bytes[OFF_MAX_EARLY_LEAVE_MIN].toUByte()

    val staffsEarlyLeaveCount: UByte get() = bytes[OFF_STAFFS_EARLY_LEAVE_COUNT].toUByte()

    val staffsRequired: UByte get() = bytes[OFF_STAFFS_REQUIRED].toUByte()

    val availability: UByte get() = bytes[OFF_AVAILABILITY].toUByte()

    val shiftType: UByte get() = bytes[OFF_SHIFT_TYPE].toUByte()

    val gender: UByte get() = bytes[OFF_GENDER].toUByte()

    val pad: Int get() = OFF_PAD

    fun populate(
        id: ULong,
        earliestStart: UShort,
        latestStart: UShort,
        idealStart: UShort,
        permissionedFrom: UShort,
        permissionedTo: UShort,
        durationMins: UShort,
        maxLateMins: UByte,
        weight: UByte,
        maxEarlyLeaveMin: UByte,
        staffsEarlyLeaveCount: UByte,
        staffsRequired: UByte,
        availability: UByte,
        shiftType: UByte,
        gender: UByte,
    ) {
        bytes.writeLongLe(OFF_ID, id.toLong())
        bytes.writeShortLe(OFF_EARLIEST_START, earliestStart.toShort())
        bytes.writeShortLe(OFF_LATEST_START, latestStart.toShort())
        bytes.writeShortLe(OFF_IDEAL_START, idealStart.toShort())
        bytes.writeShortLe(OFF_PERMISSIONED_FROM, permissionedFrom.toShort())
        bytes.writeShortLe(OFF_PERMISSIONED_TO, permissionedTo.toShort())
        bytes.writeShortLe(OFF_DURATION_MINS, durationMins.toShort())
        bytes[OFF_MAX_LATE_MINS] = maxLateMins.toByte()
        bytes[OFF_WEIGHT] = weight.toByte()
        bytes[OFF_MAX_EARLY_LEAVE_MIN] = maxEarlyLeaveMin.toByte()
        bytes[OFF_STAFFS_EARLY_LEAVE_COUNT] = staffsEarlyLeaveCount.toByte()
        bytes[OFF_STAFFS_REQUIRED] = staffsRequired.toByte()
        bytes[OFF_AVAILABILITY] = availability.toByte()
        bytes[OFF_SHIFT_TYPE] = shiftType.toByte()
        bytes[OFF_GENDER] = gender.toByte()
    }
}
