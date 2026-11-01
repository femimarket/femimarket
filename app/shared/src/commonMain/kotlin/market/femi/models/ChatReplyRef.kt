//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_POST_ID = 0
//private const val OFF_LINK_TYPE = 8
//private const val OFF_PAD = 9
//
//const val CHAT_REPLY_RECORD_STRIDE = 64
//
//@JvmInline
//value class ChatReplyRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / CHAT_REPLY_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * CHAT_REPLY_RECORD_STRIDE
//    }
//
//    fun postId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_POST_ID).toULong()
//
//    fun linkType(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_LINK_TYPE].toUByte()
//
//    fun pad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PAD
//
//    fun write(
//        index: Int = 0,
//        baseOffset: Int = 0,
//        postId: ULong = postId(index, baseOffset),
//        linkType: UByte = linkType(index, baseOffset),
//    ) {
//        val offset = offsetOf(index, baseOffset)
//        bytes.writeLongLe(offset + OFF_POST_ID, postId.toLong())
//        bytes[offset + OFF_LINK_TYPE] = linkType.toByte()
//    }
//}
//