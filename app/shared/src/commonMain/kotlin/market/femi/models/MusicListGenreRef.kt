//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_ID = 0
//private const val OFF_KIND = 8
//private const val OFF_HEADER_PAD = 10
//private const val OFF_VALUE = 16
//private const val OFF_PAD = 48
//
//private const val LEN_VALUE = 32
//
//const val MUSIC_LIST_GENRE_RECORD_STRIDE = 64
//
//const val MUSIC_LIST_GENRE_OP_NONE: UByte = 0u
//const val MUSIC_LIST_GENRE_OP_EQ: UByte = 1u
//const val MUSIC_LIST_GENRE_OP_GT: UByte = 2u
//const val MUSIC_LIST_GENRE_OP_GTE: UByte = 3u
//const val MUSIC_LIST_GENRE_OP_LT: UByte = 4u
//const val MUSIC_LIST_GENRE_OP_LTE: UByte = 5u
//const val MUSIC_LIST_GENRE_OP_STARTS_WITH: UByte = 6u
//const val MUSIC_LIST_GENRE_OP_CONTAINS: UByte = 7u
//
//const val MUSIC_LIST_GENRE_FIELD_ID: UInt = 0u
//const val MUSIC_LIST_GENRE_FIELD_VALUE: UInt = 1u
//
//@JvmInline
//value class MusicListGenreRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / MUSIC_LIST_GENRE_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * MUSIC_LIST_GENRE_RECORD_STRIDE
//    }
//
//    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()
//
//    fun kind(index: Int = 0, baseOffset: Int = 0): UShort = bytes.readShortLe(offsetOf(index, baseOffset) + OFF_KIND).toUShort()
//
//    fun headerPad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_HEADER_PAD
//
//    fun value(index: Int = 0, baseOffset: Int = 0): String = bytes.text(offsetOf(index, baseOffset) + OFF_VALUE, LEN_VALUE)
//
//    fun pad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PAD
//
//    fun write(
//        index: Int = 0,
//        baseOffset: Int = 0,
//        id: ULong = id(index, baseOffset),
//        kind: UShort = kind(index, baseOffset),
//        value: String = value(index, baseOffset),
//    ) {
//        val offset = offsetOf(index, baseOffset)
//        bytes.writeLongLe(offset + OFF_ID, id.toLong())
//        bytes.writeShortLe(offset + OFF_KIND, kind.toShort())
//        bytes.writeText(offset + OFF_VALUE, LEN_VALUE, value)
//    }
//}
//