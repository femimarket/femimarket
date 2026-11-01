//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_POST_ID = 0
//private const val OFF_RECORDS_TEXT_ID = 8
//private const val OFF_STRICTNESS = 16
//private const val OFF_FAVOR = 17
//private const val OFF_LAWLESS = 18
//private const val OFF_COMPUTE = 19
//private const val OFF_PAD = 20
//
//const val ROTA_GENERATE_RECORD_STRIDE = 64
//
//@JvmInline
//value class RotaGenerateRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / ROTA_GENERATE_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * ROTA_GENERATE_RECORD_STRIDE
//    }
//
//    fun postId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_POST_ID).toULong()
//
//    fun recordsTextId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_RECORDS_TEXT_ID).toULong()
//
//    fun strictness(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_STRICTNESS].toUByte()
//
//    fun favor(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_FAVOR].toUByte()
//
//    fun lawless(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_LAWLESS].toUByte()
//
//    fun compute(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_COMPUTE].toUByte()
//
//    fun pad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PAD
//
//    fun write(
//        index: Int = 0,
//        baseOffset: Int = 0,
//        postId: ULong = postId(index, baseOffset),
//        recordsTextId: ULong = recordsTextId(index, baseOffset),
//        strictness: UByte = strictness(index, baseOffset),
//        favor: UByte = favor(index, baseOffset),
//        lawless: UByte = lawless(index, baseOffset),
//        compute: UByte = compute(index, baseOffset),
//    ) {
//        val offset = offsetOf(index, baseOffset)
//        bytes.writeLongLe(offset + OFF_POST_ID, postId.toLong())
//        bytes.writeLongLe(offset + OFF_RECORDS_TEXT_ID, recordsTextId.toLong())
//        bytes[offset + OFF_STRICTNESS] = strictness.toByte()
//        bytes[offset + OFF_FAVOR] = favor.toByte()
//        bytes[offset + OFF_LAWLESS] = lawless.toByte()
//        bytes[offset + OFF_COMPUTE] = compute.toByte()
//    }
//}
//