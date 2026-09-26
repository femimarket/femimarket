package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_KIND = 8
private const val OFF_HEADER_PAD = 10
private const val OFF_USER_ID = 16
private const val OFF_AVAILABILITY = 24
private const val OFF_BREAK_MINS = 32
private const val OFF_BREAK_REQUIRED_AFTER_MINS = 34
private const val OFF_TRANSPORT = 36
private const val OFF_DISTINCT_STAFF_PER_DAY = 37
private const val OFF_STAFF_CALL_PER_DAY = 38
private const val OFF_USERNAME = 39
private const val OFF_PAD = 51

private const val LEN_USERNAME = 12

const val USER_LIST_META_STRIDE = 64

const val USER_LIST_META_TRANSPORT_PUBLIC: UByte = 0u

@JvmInline
value class UserListMetaRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / USER_LIST_META_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * USER_LIST_META_STRIDE
    }

    fun id(index: Int = 0): ULong = bytes.readLongLe(offsetOf(index, OFF_ID)).toULong()

    fun kind(index: Int = 0): UShort = bytes.readShortLe(offsetOf(index, OFF_KIND)).toUShort()

    fun headerPad(index: Int = 0): Int = offsetOf(index, OFF_HEADER_PAD)

    fun userId(index: Int = 0): ULong = bytes.readLongLe(offsetOf(index, OFF_USER_ID)).toULong()

    fun availability(index: Int = 0): ULong = bytes.readLongLe(offsetOf(index, OFF_AVAILABILITY)).toULong()

    fun breakMins(index: Int = 0): UShort = bytes.readShortLe(offsetOf(index, OFF_BREAK_MINS)).toUShort()

    fun breakRequiredAfterMins(index: Int = 0): UShort = bytes.readShortLe(offsetOf(index, OFF_BREAK_REQUIRED_AFTER_MINS)).toUShort()

    fun transport(index: Int = 0): UByte = bytes[offsetOf(index, OFF_TRANSPORT)].toUByte()

    fun distinctStaffPerDay(index: Int = 0): UByte = bytes[offsetOf(index, OFF_DISTINCT_STAFF_PER_DAY)].toUByte()

    fun staffCallPerDay(index: Int = 0): UByte = bytes[offsetOf(index, OFF_STAFF_CALL_PER_DAY)].toUByte()

    fun username(index: Int = 0): String = bytes.text(offsetOf(index, OFF_USERNAME), LEN_USERNAME)

    fun pad(index: Int = 0): Int = offsetOf(index, OFF_PAD)

    fun write(
        index: Int = 0,
        id: ULong = id(index),
        kind: UShort = kind(index),
        userId: ULong = userId(index),
        availability: ULong = availability(index),
        breakMins: UShort = breakMins(index),
        breakRequiredAfterMins: UShort = breakRequiredAfterMins(index),
        transport: UByte = transport(index),
        distinctStaffPerDay: UByte = distinctStaffPerDay(index),
        staffCallPerDay: UByte = staffCallPerDay(index),
        username: String = username(index),
    ) {
        bytes.writeLongLe(offsetOf(index, OFF_ID), id.toLong())
        bytes.writeShortLe(offsetOf(index, OFF_KIND), kind.toShort())
        bytes.writeLongLe(offsetOf(index, OFF_USER_ID), userId.toLong())
        bytes.writeLongLe(offsetOf(index, OFF_AVAILABILITY), availability.toLong())
        bytes.writeShortLe(offsetOf(index, OFF_BREAK_MINS), breakMins.toShort())
        bytes.writeShortLe(offsetOf(index, OFF_BREAK_REQUIRED_AFTER_MINS), breakRequiredAfterMins.toShort())
        bytes[offsetOf(index, OFF_TRANSPORT)] = transport.toByte()
        bytes[offsetOf(index, OFF_DISTINCT_STAFF_PER_DAY)] = distinctStaffPerDay.toByte()
        bytes[offsetOf(index, OFF_STAFF_CALL_PER_DAY)] = staffCallPerDay.toByte()
        bytes.writeText(offsetOf(index, OFF_USERNAME), LEN_USERNAME, username)
    }
}
