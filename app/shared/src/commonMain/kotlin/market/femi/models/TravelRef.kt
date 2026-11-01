//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_PRESENCE_MASK = 0
//private const val OFF_FROM_LAT = 8
//private const val OFF_FROM_LONG = 16
//private const val OFF_TO_LAT = 24
//private const val OFF_TO_LONG = 32
//private const val OFF_TRANSPORT = 40
//private const val OFF_TRAVEL_MINS = 44
//private const val OFF_DEPARTURE_TIME = 48
//
//private const val MASK_DEPARTURE_TIME: ULong = 0x1u
//
//const val TRAVEL_RECORD_STRIDE = 56
//
//const val TRAVEL_TRANSPORT_PUBLIC: UByte = 0u
//const val TRAVEL_TRANSPORT_CAR1: UByte = 1u
//const val TRAVEL_TRANSPORT_SCOOTER0: UByte = 2u
//const val TRAVEL_TRANSPORT_BIKE0: UByte = 3u
//
//@JvmInline
//value class TravelRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / TRAVEL_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * TRAVEL_RECORD_STRIDE
//    }
//
//    private fun presenceMask(index: Int, baseOffset: Int): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_PRESENCE_MASK).toULong()
//
//    fun fromLat(index: Int = 0, baseOffset: Int = 0): Double = Double.fromBits(bytes.readLongLe(offsetOf(index, baseOffset) + OFF_FROM_LAT))
//
//    fun fromLong(index: Int = 0, baseOffset: Int = 0): Double = Double.fromBits(bytes.readLongLe(offsetOf(index, baseOffset) + OFF_FROM_LONG))
//
//    fun toLat(index: Int = 0, baseOffset: Int = 0): Double = Double.fromBits(bytes.readLongLe(offsetOf(index, baseOffset) + OFF_TO_LAT))
//
//    fun toLong(index: Int = 0, baseOffset: Int = 0): Double = Double.fromBits(bytes.readLongLe(offsetOf(index, baseOffset) + OFF_TO_LONG))
//
//    fun transport(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_TRANSPORT].toUByte()
//
//    fun travelMins(index: Int = 0, baseOffset: Int = 0): Int = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_TRAVEL_MINS)
//
//    fun departureTime(index: Int = 0, baseOffset: Int = 0): Long? =
//        if ((presenceMask(index, baseOffset) and MASK_DEPARTURE_TIME) != 0UL) bytes.readLongLe(offsetOf(index, baseOffset) + OFF_DEPARTURE_TIME) else null
//
//    fun write(
//        index: Int = 0,
//        baseOffset: Int = 0,
//        fromLat: Double = fromLat(index, baseOffset),
//        fromLong: Double = fromLong(index, baseOffset),
//        toLat: Double = toLat(index, baseOffset),
//        toLong: Double = toLong(index, baseOffset),
//        transport: UByte = transport(index, baseOffset),
//        travelMins: Int = travelMins(index, baseOffset),
//        departureTime: Long? = departureTime(index, baseOffset),
//    ) {
//        val offset = offsetOf(index, baseOffset)
//        var newMask = 0UL
//        if (departureTime != null) newMask = newMask or MASK_DEPARTURE_TIME
//        bytes.writeLongLe(offset + OFF_PRESENCE_MASK, newMask.toLong())
//        bytes.writeLongLe(offset + OFF_FROM_LAT, fromLat.toRawBits())
//        bytes.writeLongLe(offset + OFF_FROM_LONG, fromLong.toRawBits())
//        bytes.writeLongLe(offset + OFF_TO_LAT, toLat.toRawBits())
//        bytes.writeLongLe(offset + OFF_TO_LONG, toLong.toRawBits())
//        bytes[offset + OFF_TRANSPORT] = transport.toByte()
//        bytes.writeIntLe(offset + OFF_TRAVEL_MINS, travelMins)
//        bytes.writeLongLe(offset + OFF_DEPARTURE_TIME, departureTime ?: 0L)
//    }
//}
//