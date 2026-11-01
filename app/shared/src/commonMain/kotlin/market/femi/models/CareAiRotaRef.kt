//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_ASSET_ID = 0
//private const val OFF_ROTA_ID = 8
//private const val OFF_AVAILABILITY = 16
//private const val OFF_PAD = 17
//
//const val CARE_AI_ROTA_RECORD_STRIDE = 64
//
//@JvmInline
//value class CareAiRotaRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / CARE_AI_ROTA_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * CARE_AI_ROTA_RECORD_STRIDE
//    }
//
//    fun assetId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ASSET_ID).toULong()
//
//    fun rotaId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ROTA_ID).toULong()
//
//    fun availability(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_AVAILABILITY].toUByte()
//
//    fun pad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PAD
//
//    fun write(
//        index: Int = 0,
//        baseOffset: Int = 0,
//        assetId: ULong = assetId(index, baseOffset),
//        rotaId: ULong = rotaId(index, baseOffset),
//        availability: UByte = availability(index, baseOffset),
//    ) {
//        val offset = offsetOf(index, baseOffset)
//        bytes.writeLongLe(offset + OFF_ASSET_ID, assetId.toLong())
//        bytes.writeLongLe(offset + OFF_ROTA_ID, rotaId.toLong())
//        bytes[offset + OFF_AVAILABILITY] = availability.toByte()
//    }
//}
//