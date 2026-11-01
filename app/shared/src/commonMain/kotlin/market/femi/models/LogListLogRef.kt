//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_ID = 0
//private const val OFF_KIND = 8
//private const val OFF_HEADER_PAD = 10
//private const val OFF_ASSET_ID = 16
//private const val OFF_PASSWORD = 24
//private const val OFF_TIMESTAMP = 56
//
//private const val LEN_PASSWORD = 32
//
//const val LOG_LIST_LOG_RECORD_STRIDE = 64
//
//@JvmInline
//value class LogListLogRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / LOG_LIST_LOG_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * LOG_LIST_LOG_RECORD_STRIDE
//    }
//
//    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()
//
//    fun kind(index: Int = 0, baseOffset: Int = 0): UShort = bytes.readShortLe(offsetOf(index, baseOffset) + OFF_KIND).toUShort()
//
//    fun headerPad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_HEADER_PAD
//
//    fun assetId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ASSET_ID).toULong()
//
//    fun password(index: Int = 0, baseOffset: Int = 0): String = bytes.text(offsetOf(index, baseOffset) + OFF_PASSWORD, LEN_PASSWORD)
//
//    fun timestamp(index: Int = 0, baseOffset: Int = 0): Long = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_TIMESTAMP)
//
//    fun write(
//        index: Int = 0,
//        baseOffset: Int = 0,
//        id: ULong = id(index, baseOffset),
//        kind: UShort = kind(index, baseOffset),
//        assetId: ULong = assetId(index, baseOffset),
//        password: String = password(index, baseOffset),
//        timestamp: Long = timestamp(index, baseOffset),
//    ) {
//        val offset = offsetOf(index, baseOffset)
//        bytes.writeLongLe(offset + OFF_ID, id.toLong())
//        bytes.writeShortLe(offset + OFF_KIND, kind.toShort())
//        bytes.writeLongLe(offset + OFF_ASSET_ID, assetId.toLong())
//        bytes.writeText(offset + OFF_PASSWORD, LEN_PASSWORD, password)
//        bytes.writeLongLe(offset + OFF_TIMESTAMP, timestamp)
//    }
//}
//