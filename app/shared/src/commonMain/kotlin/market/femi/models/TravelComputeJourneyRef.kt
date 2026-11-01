//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_PRESENCE_MASK = 0
//private const val OFF_FROM_LAT = 8
//private const val OFF_FROM_LONG = 16
//private const val OFF_TO_LAT = 24
//private const val OFF_TO_LONG = 32
//private const val OFF_DEPARTURE_TIME = 40
//private const val OFF_DATE = 48
//private const val OFF_TRAVEL_MINS = 52
//private const val OFF_TRANSPORT = 56
//private const val OFF_PAD = 57
//
//const val TRAVEL_COMPUTE_JOURNEY_RECORD_STRIDE = 64
//
//const val TRAVEL_COMPUTE_JOURNEY_TRANSPORT_PUBLIC: UByte = 0u
//const val TRAVEL_COMPUTE_JOURNEY_TRANSPORT_CAR1: UByte = 1u
//const val TRAVEL_COMPUTE_JOURNEY_TRANSPORT_SCOOTER0: UByte = 2u
//const val TRAVEL_COMPUTE_JOURNEY_TRANSPORT_BIKE0: UByte = 3u
//
//const val TRAVEL_COMPUTE_JOURNEY_MASK_DEPARTURE_TIME: ULong = 0x1uL
//
//@JvmInline
//value class TravelComputeJourneyRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / TRAVEL_COMPUTE_JOURNEY_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * TRAVEL_COMPUTE_JOURNEY_RECORD_STRIDE
//    }
//
//    fun presenceMask(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PRESENCE_MASK
//
//    fun fromLat(index: Int = 0, baseOffset: Int = 0): Double = Double.fromBits(bytes.readLongLe(offsetOf(index, baseOffset) + OFF_FROM_LAT))
//
//    fun fromLong(index: Int = 0, baseOffset: Int = 0): Double = Double.fromBits(bytes.readLongLe(offsetOf(index, baseOffset) + OFF_FROM_LONG))
//
//    fun toLat(index: Int = 0, baseOffset: Int = 0): Double = Double.fromBits(bytes.readLongLe(offsetOf(index, baseOffset) + OFF_TO_LAT))
//
//    fun toLong(index: Int = 0, baseOffset: Int = 0): Double = Double.fromBits(bytes.readLongLe(offsetOf(index, baseOffset) + OFF_TO_LONG))
//
//    fun departureTime(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_DEPARTURE_TIME
//
//    fun date(index: Int = 0, baseOffset: Int = 0): Int = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_DATE)
//
//    fun travelMins(index: Int = 0, baseOffset: Int = 0): Int = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_TRAVEL_MINS)
//
//    fun transport(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_TRANSPORT].toUByte()
//
//    fun pad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PAD
//
//    fun write(
//        index: Int = 0,
//        baseOffset: Int = 0,
//        fromLat: Double = fromLat(index, baseOffset),
//        fromLong: Double = fromLong(index, baseOffset),
//        toLat: Double = toLat(index, baseOffset),
//        toLong: Double = toLong(index, baseOffset),
//        date: Int = date(index, baseOffset),
//        travelMins: Int = travelMins(index, baseOffset),
//        transport: UByte = transport(index, baseOffset),
//    ) {
//        val offset = offsetOf(index, baseOffset)
//        bytes.writeLongLe(offset + OFF_FROM_LAT, fromLat.toRawBits())
//        bytes.writeLongLe(offset + OFF_FROM_LONG, fromLong.toRawBits())
//        bytes.writeLongLe(offset + OFF_TO_LAT, toLat.toRawBits())
//        bytes.writeLongLe(offset + OFF_TO_LONG, toLong.toRawBits())
//        bytes.writeIntLe(offset + OFF_DATE, date)
//        bytes.writeIntLe(offset + OFF_TRAVEL_MINS, travelMins)
//        bytes[offset + OFF_TRANSPORT] = transport.toByte()
//    }
//}
//
//fun travelComputeJourneyTransportLabel(transport: UByte): String = when (transport) {
//    TRAVEL_COMPUTE_JOURNEY_TRANSPORT_PUBLIC -> "TRAVEL_COMPUTE_JOURNEY_TRANSPORT_PUBLIC"
//    TRAVEL_COMPUTE_JOURNEY_TRANSPORT_CAR1 -> "TRAVEL_COMPUTE_JOURNEY_TRANSPORT_CAR1"
//    TRAVEL_COMPUTE_JOURNEY_TRANSPORT_SCOOTER0 -> "TRAVEL_COMPUTE_JOURNEY_TRANSPORT_SCOOTER0"
//    TRAVEL_COMPUTE_JOURNEY_TRANSPORT_BIKE0 -> "TRAVEL_COMPUTE_JOURNEY_TRANSPORT_BIKE0"
//    else -> error("TravelComputeJourneyDto.transport $transport")
//}
//