//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_PAD = 0
//
//const val USER_NAME_SEARCH_RECORD_STRIDE = 64
//
//@JvmInline
//value class UserNameSearchRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / USER_NAME_SEARCH_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * USER_NAME_SEARCH_RECORD_STRIDE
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