//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_ID = 0
//private const val OFF_KIND = 8
//private const val OFF_HEADER_PAD = 10
//private const val OFF_USER_ID = 16
//private const val OFF_POST_ID = 24
//private const val OFF_TIMESTAMP = 32
//private const val OFF_PAD = 40
//
//const val CHAT_LIST_READ_RECORD_STRIDE = 64
//
//const val CHAT_LIST_READ_OP_NONE: UByte = 0u
//const val CHAT_LIST_READ_OP_EQ: UByte = 1u
//const val CHAT_LIST_READ_OP_GT: UByte = 2u
//const val CHAT_LIST_READ_OP_GTE: UByte = 3u
//const val CHAT_LIST_READ_OP_LT: UByte = 4u
//const val CHAT_LIST_READ_OP_LTE: UByte = 5u
//
//const val CHAT_LIST_READ_FIELD_ID: UInt = 0u
//const val CHAT_LIST_READ_FIELD_USER_ID: UInt = 1u
//const val CHAT_LIST_READ_FIELD_POST_ID: UInt = 2u
//const val CHAT_LIST_READ_FIELD_TIMESTAMP: UInt = 3u
//
//@JvmInline
//value class ChatListReadRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / CHAT_LIST_READ_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * CHAT_LIST_READ_RECORD_STRIDE
//    }
//
//    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()
//
//    fun kind(index: Int = 0, baseOffset: Int = 0): UShort = bytes.readShortLe(offsetOf(index, baseOffset) + OFF_KIND).toUShort()
//
//    fun headerPad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_HEADER_PAD
//
//    fun userId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_USER_ID).toULong()
//
//    fun postId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_POST_ID).toULong()
//
//    fun timestamp(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_TIMESTAMP).toULong()
//
//    fun pad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PAD
//
//    fun write(
//        index: Int = 0,
//        baseOffset: Int = 0,
//        id: ULong = id(index, baseOffset),
//        kind: UShort = kind(index, baseOffset),
//        userId: ULong = userId(index, baseOffset),
//        postId: ULong = postId(index, baseOffset),
//        timestamp: ULong = timestamp(index, baseOffset),
//    ) {
//        val offset = offsetOf(index, baseOffset)
//        bytes.writeLongLe(offset + OFF_ID, id.toLong())
//        bytes.writeShortLe(offset + OFF_KIND, kind.toShort())
//        bytes.writeLongLe(offset + OFF_USER_ID, userId.toLong())
//        bytes.writeLongLe(offset + OFF_POST_ID, postId.toLong())
//        bytes.writeLongLe(offset + OFF_TIMESTAMP, timestamp.toLong())
//    }
//}
//