//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_ID = 0
//private const val OFF_KIND = 8
//private const val OFF_HEADER_PAD = 10
//private const val OFF_FROM_USER_ID = 16
//private const val OFF_TO_USER_ID = 24
//private const val OFF_CAR = 32
//private const val OFF_BIKE = 33
//private const val OFF_WALK = 34
//private const val OFF_TRANSIT = 35
//private const val OFF_PAD = 36
//
//const val CARE_LIST_TRAVEL_RECORD_STRIDE = 64
//
//const val CARE_LIST_TRAVEL_OP_NONE: UByte = 0u
//const val CARE_LIST_TRAVEL_OP_EQ: UByte = 1u
//const val CARE_LIST_TRAVEL_OP_GT: UByte = 2u
//const val CARE_LIST_TRAVEL_OP_GTE: UByte = 3u
//const val CARE_LIST_TRAVEL_OP_LT: UByte = 4u
//const val CARE_LIST_TRAVEL_OP_LTE: UByte = 5u
//
//const val CARE_LIST_TRAVEL_FIELD_ID: UInt = 0u
//const val CARE_LIST_TRAVEL_FIELD_FROM_USER_ID: UInt = 1u
//const val CARE_LIST_TRAVEL_FIELD_TO_USER_ID: UInt = 2u
//const val CARE_LIST_TRAVEL_FIELD_CAR: UInt = 3u
//const val CARE_LIST_TRAVEL_FIELD_BIKE: UInt = 4u
//const val CARE_LIST_TRAVEL_FIELD_WALK: UInt = 5u
//const val CARE_LIST_TRAVEL_FIELD_TRANSIT: UInt = 6u
//
//@JvmInline
//value class CareListTravelRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / CARE_LIST_TRAVEL_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * CARE_LIST_TRAVEL_RECORD_STRIDE
//    }
//
//    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()
//
//    fun kind(index: Int = 0, baseOffset: Int = 0): UShort = bytes.readShortLe(offsetOf(index, baseOffset) + OFF_KIND).toUShort()
//
//    fun headerPad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_HEADER_PAD
//
//    fun fromUserId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_FROM_USER_ID).toULong()
//
//    fun toUserId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_TO_USER_ID).toULong()
//
//    fun car(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_CAR].toUByte()
//
//    fun bike(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_BIKE].toUByte()
//
//    fun walk(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_WALK].toUByte()
//
//    fun transit(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_TRANSIT].toUByte()
//
//    fun pad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PAD
//
//    fun write(
//        index: Int = 0,
//        baseOffset: Int = 0,
//        id: ULong = id(index, baseOffset),
//        kind: UShort = kind(index, baseOffset),
//        fromUserId: ULong = fromUserId(index, baseOffset),
//        toUserId: ULong = toUserId(index, baseOffset),
//        car: UByte = car(index, baseOffset),
//        bike: UByte = bike(index, baseOffset),
//        walk: UByte = walk(index, baseOffset),
//        transit: UByte = transit(index, baseOffset),
//    ) {
//        val offset = offsetOf(index, baseOffset)
//        bytes.writeLongLe(offset + OFF_ID, id.toLong())
//        bytes.writeShortLe(offset + OFF_KIND, kind.toShort())
//        bytes.writeLongLe(offset + OFF_FROM_USER_ID, fromUserId.toLong())
//        bytes.writeLongLe(offset + OFF_TO_USER_ID, toUserId.toLong())
//        bytes[offset + OFF_CAR] = car.toByte()
//        bytes[offset + OFF_BIKE] = bike.toByte()
//        bytes[offset + OFF_WALK] = walk.toByte()
//        bytes[offset + OFF_TRANSIT] = transit.toByte()
//    }
//}
//