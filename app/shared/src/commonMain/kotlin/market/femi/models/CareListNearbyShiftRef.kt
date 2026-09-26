package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_MIN = 8
private const val OFF_MAX = 12
private const val OFF_POSTCODE = 16
private const val OFF_PAD = 26

private const val LEN_POSTCODE = 10

const val CARE_LIST_NEARBY_SHIFT_STRIDE = 64

@JvmInline
value class CareListNearbyShiftRef(val bytes: ByteArray) {

    companion object {
        operator fun invoke(): CareListNearbyShiftRef = CareListNearbyShiftRef(ByteArray(CARE_LIST_NEARBY_SHIFT_STRIDE))
    }

    val id: ULong get() = bytes.readLongLe(OFF_ID).toULong()

    val min: UInt get() = bytes.readIntLe(OFF_MIN).toUInt()

    val max: UInt get() = bytes.readIntLe(OFF_MAX).toUInt()

    val postcode: String get() = bytes.text(OFF_POSTCODE, LEN_POSTCODE)

    val pad: Int get() = OFF_PAD

    fun populate(id: ULong, min: UInt, max: UInt, postcode: String) {
        bytes.writeLongLe(OFF_ID, id.toLong())
        bytes.writeIntLe(OFF_MIN, min.toInt())
        bytes.writeIntLe(OFF_MAX, max.toInt())
        bytes.writeText(OFF_POSTCODE, LEN_POSTCODE, postcode)
    }
}
