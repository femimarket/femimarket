package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_PRESENCE_MASK = 0
private const val OFF_FROM_LAT = 8
private const val OFF_FROM_LONG = 16
private const val OFF_TO_LAT = 24
private const val OFF_TO_LONG = 32
private const val OFF_DATE = 40

private const val MASK_DATE: ULong = 0x1u

const val TRAVEL_COMPUTE_JOURNEY_STRIDE = 48

@JvmInline
value class TravelComputeJourneyRef(val bytes: ByteArray) {

    companion object {
        operator fun invoke(): TravelComputeJourneyRef = TravelComputeJourneyRef(ByteArray(TRAVEL_COMPUTE_JOURNEY_STRIDE))
    }

    private val presenceMask: ULong get() = bytes.readLongLe(OFF_PRESENCE_MASK).toULong()

    val fromLat: Double get() = Double.fromBits(bytes.readLongLe(OFF_FROM_LAT))

    val fromLong: Double get() = Double.fromBits(bytes.readLongLe(OFF_FROM_LONG))

    val toLat: Double get() = Double.fromBits(bytes.readLongLe(OFF_TO_LAT))

    val toLong: Double get() = Double.fromBits(bytes.readLongLe(OFF_TO_LONG))

    val date: Int? get() = if ((presenceMask and MASK_DATE) != 0UL) bytes.readIntLe(OFF_DATE) else null

    fun populate(fromLat: Double, fromLong: Double, toLat: Double, toLong: Double, date: Int?) {
        bytes.writeLongLe(OFF_PRESENCE_MASK, (if (date != null) MASK_DATE else 0UL).toLong())
        bytes.writeLongLe(OFF_FROM_LAT, fromLat.toRawBits())
        bytes.writeLongLe(OFF_FROM_LONG, fromLong.toRawBits())
        bytes.writeLongLe(OFF_TO_LAT, toLat.toRawBits())
        bytes.writeLongLe(OFF_TO_LONG, toLong.toRawBits())
        bytes.writeIntLe(OFF_DATE, date ?: 0)
    }
}
