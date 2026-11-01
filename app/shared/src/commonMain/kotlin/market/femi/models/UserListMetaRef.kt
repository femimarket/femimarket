//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_ID = 0
//private const val OFF_KIND = 8
//private const val OFF_HEADER_PAD = 10
//private const val OFF_USER_ID = 16
//private const val OFF_AVAILABILITY = 24
//private const val OFF_BREAK_MINS = 32
//private const val OFF_BREAK_REQUIRED_AFTER_MINS = 34
//private const val OFF_TRANSPORT = 36
//private const val OFF_DISTINCT_STAFF_PER_DAY = 37
//private const val OFF_STAFF_CALL_PER_DAY = 38
//private const val OFF_USERNAME = 39
//private const val OFF_PAD = 51
//
//private const val LEN_USERNAME = 12
//
//const val USER_LIST_META_RECORD_STRIDE = 64
//
//const val USER_LIST_META_AVAILABILITY_MONDAY_MORNING: ULong = 0x1uL
//const val USER_LIST_META_AVAILABILITY_MONDAY_LUNCH: ULong = 0x2uL
//const val USER_LIST_META_AVAILABILITY_MONDAY_TEA: ULong = 0x4uL
//const val USER_LIST_META_AVAILABILITY_MONDAY_EVENING: ULong = 0x8uL
//const val USER_LIST_META_AVAILABILITY_MONDAY_NIGHT: ULong = 0x10uL
//const val USER_LIST_META_AVAILABILITY_TUESDAY_MORNING: ULong = 0x20uL
//const val USER_LIST_META_AVAILABILITY_TUESDAY_LUNCH: ULong = 0x40uL
//const val USER_LIST_META_AVAILABILITY_TUESDAY_TEA: ULong = 0x80uL
//const val USER_LIST_META_AVAILABILITY_TUESDAY_EVENING: ULong = 0x100uL
//const val USER_LIST_META_AVAILABILITY_TUESDAY_NIGHT: ULong = 0x200uL
//const val USER_LIST_META_AVAILABILITY_WEDNESDAY_MORNING: ULong = 0x400uL
//const val USER_LIST_META_AVAILABILITY_WEDNESDAY_LUNCH: ULong = 0x800uL
//const val USER_LIST_META_AVAILABILITY_WEDNESDAY_TEA: ULong = 0x1000uL
//const val USER_LIST_META_AVAILABILITY_WEDNESDAY_EVENING: ULong = 0x2000uL
//const val USER_LIST_META_AVAILABILITY_WEDNESDAY_NIGHT: ULong = 0x4000uL
//const val USER_LIST_META_AVAILABILITY_THURSDAY_MORNING: ULong = 0x8000uL
//const val USER_LIST_META_AVAILABILITY_THURSDAY_LUNCH: ULong = 0x10000uL
//const val USER_LIST_META_AVAILABILITY_THURSDAY_TEA: ULong = 0x20000uL
//const val USER_LIST_META_AVAILABILITY_THURSDAY_EVENING: ULong = 0x40000uL
//const val USER_LIST_META_AVAILABILITY_THURSDAY_NIGHT: ULong = 0x80000uL
//const val USER_LIST_META_AVAILABILITY_FRIDAY_MORNING: ULong = 0x100000uL
//const val USER_LIST_META_AVAILABILITY_FRIDAY_LUNCH: ULong = 0x200000uL
//const val USER_LIST_META_AVAILABILITY_FRIDAY_TEA: ULong = 0x400000uL
//const val USER_LIST_META_AVAILABILITY_FRIDAY_EVENING: ULong = 0x800000uL
//const val USER_LIST_META_AVAILABILITY_FRIDAY_NIGHT: ULong = 0x1000000uL
//const val USER_LIST_META_AVAILABILITY_SATURDAY_MORNING: ULong = 0x2000000uL
//const val USER_LIST_META_AVAILABILITY_SATURDAY_LUNCH: ULong = 0x4000000uL
//const val USER_LIST_META_AVAILABILITY_SATURDAY_TEA: ULong = 0x8000000uL
//const val USER_LIST_META_AVAILABILITY_SATURDAY_EVENING: ULong = 0x10000000uL
//const val USER_LIST_META_AVAILABILITY_SATURDAY_NIGHT: ULong = 0x20000000uL
//const val USER_LIST_META_AVAILABILITY_SUNDAY_MORNING: ULong = 0x40000000uL
//const val USER_LIST_META_AVAILABILITY_SUNDAY_LUNCH: ULong = 0x80000000uL
//const val USER_LIST_META_AVAILABILITY_SUNDAY_TEA: ULong = 0x100000000uL
//const val USER_LIST_META_AVAILABILITY_SUNDAY_EVENING: ULong = 0x200000000uL
//const val USER_LIST_META_AVAILABILITY_SUNDAY_NIGHT: ULong = 0x400000000uL
//const val USER_LIST_META_AVAILABILITY_MONDAY: ULong = 0x1FuL
//const val USER_LIST_META_AVAILABILITY_TUESDAY: ULong = 0x3E0uL
//const val USER_LIST_META_AVAILABILITY_WEDNESDAY: ULong = 0x7C00uL
//const val USER_LIST_META_AVAILABILITY_THURSDAY: ULong = 0xF8000uL
//const val USER_LIST_META_AVAILABILITY_FRIDAY: ULong = 0x1F00000uL
//const val USER_LIST_META_AVAILABILITY_SATURDAY: ULong = 0x3E000000uL
//const val USER_LIST_META_AVAILABILITY_SUNDAY: ULong = 0x7C0000000uL
//
//const val USER_LIST_META_TRANSPORT_PUBLIC: UByte = 0u
//
//const val USER_LIST_META_OP_NONE: UByte = 0u
//const val USER_LIST_META_OP_EQ: UByte = 1u
//const val USER_LIST_META_OP_GT: UByte = 2u
//const val USER_LIST_META_OP_GTE: UByte = 3u
//const val USER_LIST_META_OP_LT: UByte = 4u
//const val USER_LIST_META_OP_LTE: UByte = 5u
//const val USER_LIST_META_OP_STARTS_WITH: UByte = 6u
//const val USER_LIST_META_OP_CONTAINS: UByte = 7u
//
//const val USER_LIST_META_FIELD_ID: UInt = 0u
//const val USER_LIST_META_FIELD_USER_ID: UInt = 1u
//const val USER_LIST_META_FIELD_AVAILABILITY: UInt = 2u
//const val USER_LIST_META_FIELD_BREAK_MINS: UInt = 3u
//const val USER_LIST_META_FIELD_BREAK_REQUIRED_AFTER_MINS: UInt = 4u
//const val USER_LIST_META_FIELD_TRANSPORT: UInt = 5u
//const val USER_LIST_META_FIELD_DISTINCT_STAFF_PER_DAY: UInt = 6u
//const val USER_LIST_META_FIELD_STAFF_CALL_PER_DAY: UInt = 7u
//const val USER_LIST_META_FIELD_USERNAME: UInt = 8u
//
//@JvmInline
//value class UserListMetaRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / USER_LIST_META_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * USER_LIST_META_RECORD_STRIDE
//    }
//
//    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()
//
//    fun kind(index: Int = 0, baseOffset: Int = 0): UShort = bytes.readShortLe(offsetOf(index, baseOffset) + OFF_KIND).toUShort()
//
//    fun headerPad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_HEADER_PAD
//
//    fun userId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_USER_ID).toULong()
//
//    fun availability(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_AVAILABILITY).toULong()
//
//    fun breakMins(index: Int = 0, baseOffset: Int = 0): UShort = bytes.readShortLe(offsetOf(index, baseOffset) + OFF_BREAK_MINS).toUShort()
//
//    fun breakRequiredAfterMins(index: Int = 0, baseOffset: Int = 0): UShort = bytes.readShortLe(offsetOf(index, baseOffset) + OFF_BREAK_REQUIRED_AFTER_MINS).toUShort()
//
//    fun transport(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_TRANSPORT].toUByte()
//
//    fun distinctStaffPerDay(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_DISTINCT_STAFF_PER_DAY].toUByte()
//
//    fun staffCallPerDay(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_STAFF_CALL_PER_DAY].toUByte()
//
//    fun username(index: Int = 0, baseOffset: Int = 0): String = bytes.text(offsetOf(index, baseOffset) + OFF_USERNAME, LEN_USERNAME)
//
//    fun pad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PAD
//
//    fun write(
//        index: Int = 0,
//        baseOffset: Int = 0,
//        id: ULong = id(index, baseOffset),
//        kind: UShort = kind(index, baseOffset),
//        userId: ULong = userId(index, baseOffset),
//        availability: ULong = availability(index, baseOffset),
//        breakMins: UShort = breakMins(index, baseOffset),
//        breakRequiredAfterMins: UShort = breakRequiredAfterMins(index, baseOffset),
//        transport: UByte = transport(index, baseOffset),
//        distinctStaffPerDay: UByte = distinctStaffPerDay(index, baseOffset),
//        staffCallPerDay: UByte = staffCallPerDay(index, baseOffset),
//        username: String = username(index, baseOffset),
//    ) {
//        val offset = offsetOf(index, baseOffset)
//        bytes.writeLongLe(offset + OFF_ID, id.toLong())
//        bytes.writeShortLe(offset + OFF_KIND, kind.toShort())
//        bytes.writeLongLe(offset + OFF_USER_ID, userId.toLong())
//        bytes.writeLongLe(offset + OFF_AVAILABILITY, availability.toLong())
//        bytes.writeShortLe(offset + OFF_BREAK_MINS, breakMins.toShort())
//        bytes.writeShortLe(offset + OFF_BREAK_REQUIRED_AFTER_MINS, breakRequiredAfterMins.toShort())
//        bytes[offset + OFF_TRANSPORT] = transport.toByte()
//        bytes[offset + OFF_DISTINCT_STAFF_PER_DAY] = distinctStaffPerDay.toByte()
//        bytes[offset + OFF_STAFF_CALL_PER_DAY] = staffCallPerDay.toByte()
//        bytes.writeText(offset + OFF_USERNAME, LEN_USERNAME, username)
//    }
//}
//
//fun userListMetaTransportLabel(transport: UByte): String = when (transport) {
//    USER_LIST_META_TRANSPORT_PUBLIC -> "USER_LIST_META_TRANSPORT_PUBLIC"
//    else -> error("UserListMeta.transport $transport")
//}
//