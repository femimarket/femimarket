//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_ID = 0
//private const val OFF_MIN = 8
//private const val OFF_MAX = 12
//private const val OFF_POSTCODE = 16
//private const val OFF_PAD = 26
//
//private const val LEN_POSTCODE = 10
//
//const val CARE_LIST_NEARBY_SHIFT_RECORD_STRIDE = 64
//
//@JvmInline
//value class CareListNearbyShiftRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / CARE_LIST_NEARBY_SHIFT_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * CARE_LIST_NEARBY_SHIFT_RECORD_STRIDE
//    }
//
//    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()
//
//    fun min(index: Int = 0, baseOffset: Int = 0): UInt = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_MIN).toUInt()
//
//    fun max(index: Int = 0, baseOffset: Int = 0): UInt = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_MAX).toUInt()
//
//    fun postcode(index: Int = 0, baseOffset: Int = 0): String = bytes.text(offsetOf(index, baseOffset) + OFF_POSTCODE, LEN_POSTCODE)
//
//    fun pad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PAD
//
//    fun write(
//        index: Int = 0,
//        baseOffset: Int = 0,
//        id: ULong = id(index, baseOffset),
//        min: UInt = min(index, baseOffset),
//        max: UInt = max(index, baseOffset),
//        postcode: String = postcode(index, baseOffset),
//    ) {
//        val offset = offsetOf(index, baseOffset)
//        bytes.writeLongLe(offset + OFF_ID, id.toLong())
//        bytes.writeIntLe(offset + OFF_MIN, min.toInt())
//        bytes.writeIntLe(offset + OFF_MAX, max.toInt())
//        bytes.writeText(offset + OFF_POSTCODE, LEN_POSTCODE, postcode)
//    }
//}
//