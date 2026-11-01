//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_POST_ID = 0
//private const val OFF_SHIFT_ID = 8
//private const val OFF_LAT = 16
//private const val OFF_LON = 24
//private const val OFF_PHOTO_ASSET_ID = 32
//private const val OFF_PAD = 40
//
//const val CARE_AI_CLOCK_OUT_RECORD_STRIDE = 64
//
//@JvmInline
//value class CareAiClockOutRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / CARE_AI_CLOCK_OUT_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * CARE_AI_CLOCK_OUT_RECORD_STRIDE
//    }
//
//    fun postId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_POST_ID).toULong()
//
//    fun shiftId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_SHIFT_ID).toULong()
//
//    fun lat(index: Int = 0, baseOffset: Int = 0): Double = Double.fromBits(bytes.readLongLe(offsetOf(index, baseOffset) + OFF_LAT))
//
//    fun lon(index: Int = 0, baseOffset: Int = 0): Double = Double.fromBits(bytes.readLongLe(offsetOf(index, baseOffset) + OFF_LON))
//
//    fun photoAssetId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_PHOTO_ASSET_ID).toULong()
//
//    fun pad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PAD
//
//    fun write(
//        index: Int = 0,
//        baseOffset: Int = 0,
//        postId: ULong = postId(index, baseOffset),
//        shiftId: ULong = shiftId(index, baseOffset),
//        lat: Double = lat(index, baseOffset),
//        lon: Double = lon(index, baseOffset),
//        photoAssetId: ULong = photoAssetId(index, baseOffset),
//    ) {
//        val offset = offsetOf(index, baseOffset)
//        bytes.writeLongLe(offset + OFF_POST_ID, postId.toLong())
//        bytes.writeLongLe(offset + OFF_SHIFT_ID, shiftId.toLong())
//        bytes.writeLongLe(offset + OFF_LAT, lat.toRawBits())
//        bytes.writeLongLe(offset + OFF_LON, lon.toRawBits())
//        bytes.writeLongLe(offset + OFF_PHOTO_ASSET_ID, photoAssetId.toLong())
//    }
//}
//