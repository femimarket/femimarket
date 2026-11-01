//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_POST_ID = 0
//private const val OFF_PAD = 8
//
//const val ROTA_AI_RULES_RECORD_STRIDE = 64
//
//@JvmInline
//value class RotaAiRulesRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / ROTA_AI_RULES_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * ROTA_AI_RULES_RECORD_STRIDE
//    }
//
//    fun postId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_POST_ID).toULong()
//
//    fun pad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PAD
//
//    fun write(
//        index: Int = 0,
//        baseOffset: Int = 0,
//        postId: ULong = postId(index, baseOffset),
//    ) {
//        val offset = offsetOf(index, baseOffset)
//        bytes.writeLongLe(offset + OFF_POST_ID, postId.toLong())
//    }
//}
//