//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_ID = 0
//private const val OFF_KIND = 8
//private const val OFF_HEADER_PAD = 10
//private const val OFF_LINE_ID = 16
//private const val OFF_WORD_ID = 24
//private const val OFF_SORT = 32
//private const val OFF_START = 40
//private const val OFF_END = 48
//private const val OFF_PAD = 56
//
//const val MUSIC_LIST_PART_RECORD_STRIDE = 64
//
//const val MUSIC_LIST_PART_OP_NONE: UByte = 0u
//const val MUSIC_LIST_PART_OP_EQ: UByte = 1u
//const val MUSIC_LIST_PART_OP_GT: UByte = 2u
//const val MUSIC_LIST_PART_OP_GTE: UByte = 3u
//const val MUSIC_LIST_PART_OP_LT: UByte = 4u
//const val MUSIC_LIST_PART_OP_LTE: UByte = 5u
//
//const val MUSIC_LIST_PART_FIELD_ID: UInt = 0u
//const val MUSIC_LIST_PART_FIELD_LINE_ID: UInt = 1u
//const val MUSIC_LIST_PART_FIELD_WORD_ID: UInt = 2u
//
//@JvmInline
//value class MusicListPartRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / MUSIC_LIST_PART_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * MUSIC_LIST_PART_RECORD_STRIDE
//    }
//
//    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()
//
//    fun kind(index: Int = 0, baseOffset: Int = 0): UShort = bytes.readShortLe(offsetOf(index, baseOffset) + OFF_KIND).toUShort()
//
//    fun headerPad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_HEADER_PAD
//
//    fun lineId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_LINE_ID).toULong()
//
//    fun wordId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_WORD_ID).toULong()
//
//    fun sort(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_SORT).toULong()
//
//    fun start(index: Int = 0, baseOffset: Int = 0): Double = Double.fromBits(bytes.readLongLe(offsetOf(index, baseOffset) + OFF_START))
//
//    fun end(index: Int = 0, baseOffset: Int = 0): Double = Double.fromBits(bytes.readLongLe(offsetOf(index, baseOffset) + OFF_END))
//
//    fun pad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PAD
//
//    fun write(
//        index: Int = 0,
//        baseOffset: Int = 0,
//        id: ULong = id(index, baseOffset),
//        kind: UShort = kind(index, baseOffset),
//        lineId: ULong = lineId(index, baseOffset),
//        wordId: ULong = wordId(index, baseOffset),
//        sort: ULong = sort(index, baseOffset),
//        start: Double = start(index, baseOffset),
//        end: Double = end(index, baseOffset),
//    ) {
//        val offset = offsetOf(index, baseOffset)
//        bytes.writeLongLe(offset + OFF_ID, id.toLong())
//        bytes.writeShortLe(offset + OFF_KIND, kind.toShort())
//        bytes.writeLongLe(offset + OFF_LINE_ID, lineId.toLong())
//        bytes.writeLongLe(offset + OFF_WORD_ID, wordId.toLong())
//        bytes.writeLongLe(offset + OFF_SORT, sort.toLong())
//        bytes.writeLongLe(offset + OFF_START, start.toRawBits())
//        bytes.writeLongLe(offset + OFF_END, end.toRawBits())
//    }
//}
//