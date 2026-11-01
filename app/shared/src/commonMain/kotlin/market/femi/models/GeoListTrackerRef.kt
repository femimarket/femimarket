//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_ID = 0
//private const val OFF_KIND = 8
//private const val OFF_HEADER_PAD = 10
//private const val OFF_USER_ID = 16
//private const val OFF_LAT = 24
//private const val OFF_LONG = 32
//private const val OFF_TIMESTAMP = 40
//private const val OFF_PAD = 48
//
//const val GEO_LIST_TRACKER_RECORD_STRIDE = 64
//
//const val GEO_LIST_TRACKER_OP_NONE: UByte = 0u
//const val GEO_LIST_TRACKER_OP_EQ: UByte = 1u
//const val GEO_LIST_TRACKER_OP_GT: UByte = 2u
//const val GEO_LIST_TRACKER_OP_GTE: UByte = 3u
//const val GEO_LIST_TRACKER_OP_LT: UByte = 4u
//const val GEO_LIST_TRACKER_OP_LTE: UByte = 5u
//
//const val GEO_LIST_TRACKER_FIELD_ID: UInt = 0u
//const val GEO_LIST_TRACKER_FIELD_USER_ID: UInt = 1u
//const val GEO_LIST_TRACKER_FIELD_LAT: UInt = 2u
//const val GEO_LIST_TRACKER_FIELD_LONG: UInt = 3u
//const val GEO_LIST_TRACKER_FIELD_TIMESTAMP: UInt = 4u
//
//@JvmInline
//value class GeoListTrackerRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / GEO_LIST_TRACKER_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * GEO_LIST_TRACKER_RECORD_STRIDE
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
//    fun lat(index: Int = 0, baseOffset: Int = 0): Double = Double.fromBits(bytes.readLongLe(offsetOf(index, baseOffset) + OFF_LAT))
//
//    fun long(index: Int = 0, baseOffset: Int = 0): Double = Double.fromBits(bytes.readLongLe(offsetOf(index, baseOffset) + OFF_LONG))
//
//    fun timestamp(index: Int = 0, baseOffset: Int = 0): Long = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_TIMESTAMP)
//
//    fun pad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PAD
//
//    fun write(
//        index: Int = 0,
//        baseOffset: Int = 0,
//        id: ULong = id(index, baseOffset),
//        kind: UShort = kind(index, baseOffset),
//        userId: ULong = userId(index, baseOffset),
//        lat: Double = lat(index, baseOffset),
//        long: Double = long(index, baseOffset),
//        timestamp: Long = timestamp(index, baseOffset),
//    ) {
//        val offset = offsetOf(index, baseOffset)
//        bytes.writeLongLe(offset + OFF_ID, id.toLong())
//        bytes.writeShortLe(offset + OFF_KIND, kind.toShort())
//        bytes.writeLongLe(offset + OFF_USER_ID, userId.toLong())
//        bytes.writeLongLe(offset + OFF_LAT, lat.toRawBits())
//        bytes.writeLongLe(offset + OFF_LONG, long.toRawBits())
//        bytes.writeLongLe(offset + OFF_TIMESTAMP, timestamp)
//    }
//}
//