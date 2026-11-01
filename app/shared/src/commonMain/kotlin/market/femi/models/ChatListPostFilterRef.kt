//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_PAD = 0
//
//const val CHAT_LIST_POST_FILTER_RECORD_STRIDE = 64
//
//@JvmInline
//value class ChatListPostFilterRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / CHAT_LIST_POST_FILTER_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * CHAT_LIST_POST_FILTER_RECORD_STRIDE
//    }
//
//    fun pad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PAD
//
//    fun write(
//        index: Int = 0,
//        baseOffset: Int = 0,
//    ) {
//        val offset = offsetOf(index, baseOffset)
//    }
//}
//