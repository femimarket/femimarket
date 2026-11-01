//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_ID = 0
//private const val OFF_KIND = 8
//private const val OFF_HEADER_PAD = 10
//private const val OFF_LANG_ID = 16
//private const val OFF_TEXT = 24
//
//private const val LEN_TEXT = 40
//
//const val LOCALE_LIST_WORD_RECORD_STRIDE = 64
//
//const val LOCALE_LIST_WORD_OP_NONE: UByte = 0u
//const val LOCALE_LIST_WORD_OP_EQ: UByte = 1u
//const val LOCALE_LIST_WORD_OP_GT: UByte = 2u
//const val LOCALE_LIST_WORD_OP_GTE: UByte = 3u
//const val LOCALE_LIST_WORD_OP_LT: UByte = 4u
//const val LOCALE_LIST_WORD_OP_LTE: UByte = 5u
//const val LOCALE_LIST_WORD_OP_STARTS_WITH: UByte = 6u
//const val LOCALE_LIST_WORD_OP_CONTAINS: UByte = 7u
//
//const val LOCALE_LIST_WORD_FIELD_ID: UInt = 0u
//const val LOCALE_LIST_WORD_FIELD_LANG_ID: UInt = 1u
//const val LOCALE_LIST_WORD_FIELD_TEXT: UInt = 2u
//
//@JvmInline
//value class LocaleListWordRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / LOCALE_LIST_WORD_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * LOCALE_LIST_WORD_RECORD_STRIDE
//    }
//
//    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()
//
//    fun kind(index: Int = 0, baseOffset: Int = 0): UShort = bytes.readShortLe(offsetOf(index, baseOffset) + OFF_KIND).toUShort()
//
//    fun headerPad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_HEADER_PAD
//
//    fun langId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_LANG_ID).toULong()
//
//    fun text(index: Int = 0, baseOffset: Int = 0): String = bytes.text(offsetOf(index, baseOffset) + OFF_TEXT, LEN_TEXT)
//
//    fun write(
//        index: Int = 0,
//        baseOffset: Int = 0,
//        id: ULong = id(index, baseOffset),
//        kind: UShort = kind(index, baseOffset),
//        langId: ULong = langId(index, baseOffset),
//        text: String = text(index, baseOffset),
//    ) {
//        val offset = offsetOf(index, baseOffset)
//        bytes.writeLongLe(offset + OFF_ID, id.toLong())
//        bytes.writeShortLe(offset + OFF_KIND, kind.toShort())
//        bytes.writeLongLe(offset + OFF_LANG_ID, langId.toLong())
//        bytes.writeText(offset + OFF_TEXT, LEN_TEXT, text)
//    }
//}
//