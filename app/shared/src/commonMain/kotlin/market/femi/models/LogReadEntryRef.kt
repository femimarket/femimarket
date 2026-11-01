//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_LOG_ID = 0
//private const val OFF_SKIP = 8
//private const val OFF_COUNT = 16
//private const val OFF_PAD = 24
//
//const val LOG_READ_ENTRY_RECORD_STRIDE = 64
//
//const val LOG_READ_ENTRY_MAX_COUNT: ULong = 16uL
//
//@JvmInline
//value class LogReadEntryRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / LOG_READ_ENTRY_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * LOG_READ_ENTRY_RECORD_STRIDE
//    }
//
//    fun logId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_LOG_ID).toULong()
//
//    fun skip(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_SKIP).toULong()
//
//    fun count(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_COUNT).toULong()
//
//    fun pad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PAD
//
//    fun write(
//        index: Int = 0,
//        baseOffset: Int = 0,
//        logId: ULong = logId(index, baseOffset),
//        skip: ULong = skip(index, baseOffset),
//        count: ULong = count(index, baseOffset),
//    ) {
//        val offset = offsetOf(index, baseOffset)
//        bytes.writeLongLe(offset + OFF_LOG_ID, logId.toLong())
//        bytes.writeLongLe(offset + OFF_SKIP, skip.toLong())
//        bytes.writeLongLe(offset + OFF_COUNT, count.toLong())
//    }
//}
//