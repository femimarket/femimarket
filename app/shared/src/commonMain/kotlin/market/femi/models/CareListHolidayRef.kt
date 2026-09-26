package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_KIND = 8
private const val OFF_HEADER_PAD = 10
private const val OFF_STAFF_ID = 16
private const val OFF_AVAILABILITY = 24
private const val OFF_IS_ON = 25
private const val OFF_REASON = 26
private const val OFF_PAD = 58

private const val LEN_REASON = 32

const val CARE_LIST_HOLIDAY_RECORD_STRIDE = 64

const val CARE_LIST_HOLIDAY_OP_NONE: UByte = 0u
const val CARE_LIST_HOLIDAY_OP_EQ: UByte = 1u
const val CARE_LIST_HOLIDAY_OP_GT: UByte = 2u
const val CARE_LIST_HOLIDAY_OP_GTE: UByte = 3u
const val CARE_LIST_HOLIDAY_OP_LT: UByte = 4u
const val CARE_LIST_HOLIDAY_OP_LTE: UByte = 5u
const val CARE_LIST_HOLIDAY_OP_STARTS_WITH: UByte = 6u
const val CARE_LIST_HOLIDAY_OP_CONTAINS: UByte = 7u

const val CARE_LIST_HOLIDAY_FIELD_ID: UInt = 0u
const val CARE_LIST_HOLIDAY_FIELD_STAFF_ID: UInt = 1u
const val CARE_LIST_HOLIDAY_FIELD_AVAILABILITY: UInt = 2u
const val CARE_LIST_HOLIDAY_FIELD_IS_ON: UInt = 3u
const val CARE_LIST_HOLIDAY_FIELD_REASON: UInt = 4u

const val CARE_LIST_HOLIDAY_AVAILABILITY_MONDAY_MORNING: UByte = 0u
const val CARE_LIST_HOLIDAY_AVAILABILITY_MONDAY_LUNCH: UByte = 1u
const val CARE_LIST_HOLIDAY_AVAILABILITY_MONDAY_TEA: UByte = 2u
const val CARE_LIST_HOLIDAY_AVAILABILITY_MONDAY_EVENING: UByte = 3u
const val CARE_LIST_HOLIDAY_AVAILABILITY_MONDAY_NIGHT: UByte = 4u
const val CARE_LIST_HOLIDAY_AVAILABILITY_TUESDAY_MORNING: UByte = 5u
const val CARE_LIST_HOLIDAY_AVAILABILITY_TUESDAY_LUNCH: UByte = 6u
const val CARE_LIST_HOLIDAY_AVAILABILITY_TUESDAY_TEA: UByte = 7u
const val CARE_LIST_HOLIDAY_AVAILABILITY_TUESDAY_EVENING: UByte = 8u
const val CARE_LIST_HOLIDAY_AVAILABILITY_TUESDAY_NIGHT: UByte = 9u
const val CARE_LIST_HOLIDAY_AVAILABILITY_WEDNESDAY_MORNING: UByte = 10u
const val CARE_LIST_HOLIDAY_AVAILABILITY_WEDNESDAY_LUNCH: UByte = 11u
const val CARE_LIST_HOLIDAY_AVAILABILITY_WEDNESDAY_TEA: UByte = 12u
const val CARE_LIST_HOLIDAY_AVAILABILITY_WEDNESDAY_EVENING: UByte = 13u
const val CARE_LIST_HOLIDAY_AVAILABILITY_WEDNESDAY_NIGHT: UByte = 14u
const val CARE_LIST_HOLIDAY_AVAILABILITY_THURSDAY_MORNING: UByte = 15u
const val CARE_LIST_HOLIDAY_AVAILABILITY_THURSDAY_LUNCH: UByte = 16u
const val CARE_LIST_HOLIDAY_AVAILABILITY_THURSDAY_TEA: UByte = 17u
const val CARE_LIST_HOLIDAY_AVAILABILITY_THURSDAY_EVENING: UByte = 18u
const val CARE_LIST_HOLIDAY_AVAILABILITY_THURSDAY_NIGHT: UByte = 19u
const val CARE_LIST_HOLIDAY_AVAILABILITY_FRIDAY_MORNING: UByte = 20u
const val CARE_LIST_HOLIDAY_AVAILABILITY_FRIDAY_LUNCH: UByte = 21u
const val CARE_LIST_HOLIDAY_AVAILABILITY_FRIDAY_TEA: UByte = 22u
const val CARE_LIST_HOLIDAY_AVAILABILITY_FRIDAY_EVENING: UByte = 23u
const val CARE_LIST_HOLIDAY_AVAILABILITY_FRIDAY_NIGHT: UByte = 24u
const val CARE_LIST_HOLIDAY_AVAILABILITY_SATURDAY_MORNING: UByte = 25u
const val CARE_LIST_HOLIDAY_AVAILABILITY_SATURDAY_LUNCH: UByte = 26u
const val CARE_LIST_HOLIDAY_AVAILABILITY_SATURDAY_TEA: UByte = 27u
const val CARE_LIST_HOLIDAY_AVAILABILITY_SATURDAY_EVENING: UByte = 28u
const val CARE_LIST_HOLIDAY_AVAILABILITY_SATURDAY_NIGHT: UByte = 29u
const val CARE_LIST_HOLIDAY_AVAILABILITY_SUNDAY_MORNING: UByte = 30u
const val CARE_LIST_HOLIDAY_AVAILABILITY_SUNDAY_LUNCH: UByte = 31u
const val CARE_LIST_HOLIDAY_AVAILABILITY_SUNDAY_TEA: UByte = 32u
const val CARE_LIST_HOLIDAY_AVAILABILITY_SUNDAY_EVENING: UByte = 33u
const val CARE_LIST_HOLIDAY_AVAILABILITY_SUNDAY_NIGHT: UByte = 34u

@JvmInline
value class CareListHolidayRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / CARE_LIST_HOLIDAY_RECORD_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * CARE_LIST_HOLIDAY_RECORD_STRIDE
    }

    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()

    fun kind(index: Int = 0, baseOffset: Int = 0): UShort = bytes.readShortLe(offsetOf(index, baseOffset) + OFF_KIND).toUShort()

    fun headerPad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_HEADER_PAD

    fun staffId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_STAFF_ID).toULong()

    fun availability(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_AVAILABILITY].toUByte()

    fun isOn(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_IS_ON].toUByte()

    fun reason(index: Int = 0, baseOffset: Int = 0): String = bytes.text(offsetOf(index, baseOffset) + OFF_REASON, LEN_REASON)

    fun pad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PAD

    fun write(
        index: Int = 0,
        baseOffset: Int = 0,
        id: ULong = id(index, baseOffset),
        kind: UShort = kind(index, baseOffset),
        staffId: ULong = staffId(index, baseOffset),
        availability: UByte = availability(index, baseOffset),
        isOn: UByte = isOn(index, baseOffset),
        reason: String = reason(index, baseOffset),
    ) {
        val offset = offsetOf(index, baseOffset)
        bytes.writeLongLe(offset + OFF_ID, id.toLong())
        bytes.writeShortLe(offset + OFF_KIND, kind.toShort())
        bytes.writeLongLe(offset + OFF_STAFF_ID, staffId.toLong())
        bytes[offset + OFF_AVAILABILITY] = availability.toByte()
        bytes[offset + OFF_IS_ON] = isOn.toByte()
        bytes.writeText(offset + OFF_REASON, LEN_REASON, reason)
    }
}
