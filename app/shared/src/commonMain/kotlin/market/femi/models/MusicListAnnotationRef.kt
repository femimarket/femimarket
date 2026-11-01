//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_ID = 0
//private const val OFF_KIND = 8
//private const val OFF_HEADER_PAD = 10
//private const val OFF_LINE_ID = 16
//private const val OFF_ANNOTATION_TYPE = 24
//private const val OFF_VALUE = 25
//
//private const val LEN_VALUE = 39
//
//const val MUSIC_LIST_ANNOTATION_RECORD_STRIDE = 64
//
//const val MUSIC_LIST_ANNOTATION_ANNOTATION_TYPE_MEANING: UByte = 0u
//const val MUSIC_LIST_ANNOTATION_ANNOTATION_TYPE_GOAL: UByte = 1u
//
//const val MUSIC_LIST_ANNOTATION_OP_NONE: UByte = 0u
//const val MUSIC_LIST_ANNOTATION_OP_EQ: UByte = 1u
//const val MUSIC_LIST_ANNOTATION_OP_GT: UByte = 2u
//const val MUSIC_LIST_ANNOTATION_OP_GTE: UByte = 3u
//const val MUSIC_LIST_ANNOTATION_OP_LT: UByte = 4u
//const val MUSIC_LIST_ANNOTATION_OP_LTE: UByte = 5u
//const val MUSIC_LIST_ANNOTATION_OP_STARTS_WITH: UByte = 6u
//const val MUSIC_LIST_ANNOTATION_OP_CONTAINS: UByte = 7u
//
//const val MUSIC_LIST_ANNOTATION_FIELD_ID: UInt = 0u
//const val MUSIC_LIST_ANNOTATION_FIELD_LINE_ID: UInt = 1u
//const val MUSIC_LIST_ANNOTATION_FIELD_ANNOTATION_TYPE: UInt = 2u
//const val MUSIC_LIST_ANNOTATION_FIELD_VALUE: UInt = 3u
//
//@JvmInline
//value class MusicListAnnotationRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / MUSIC_LIST_ANNOTATION_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * MUSIC_LIST_ANNOTATION_RECORD_STRIDE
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
//    fun annotationType(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_ANNOTATION_TYPE].toUByte()
//
//    fun value(index: Int = 0, baseOffset: Int = 0): String = bytes.text(offsetOf(index, baseOffset) + OFF_VALUE, LEN_VALUE)
//
//    fun write(
//        index: Int = 0,
//        baseOffset: Int = 0,
//        id: ULong = id(index, baseOffset),
//        kind: UShort = kind(index, baseOffset),
//        lineId: ULong = lineId(index, baseOffset),
//        annotationType: UByte = annotationType(index, baseOffset),
//        value: String = value(index, baseOffset),
//    ) {
//        val offset = offsetOf(index, baseOffset)
//        bytes.writeLongLe(offset + OFF_ID, id.toLong())
//        bytes.writeShortLe(offset + OFF_KIND, kind.toShort())
//        bytes.writeLongLe(offset + OFF_LINE_ID, lineId.toLong())
//        bytes[offset + OFF_ANNOTATION_TYPE] = annotationType.toByte()
//        bytes.writeText(offset + OFF_VALUE, LEN_VALUE, value)
//    }
//}
//
//fun musicListAnnotationAnnotationTypeLabel(annotationType: UByte): String = when (annotationType) {
//    MUSIC_LIST_ANNOTATION_ANNOTATION_TYPE_MEANING -> "MUSIC_LIST_ANNOTATION_ANNOTATION_TYPE_MEANING"
//    MUSIC_LIST_ANNOTATION_ANNOTATION_TYPE_GOAL -> "MUSIC_LIST_ANNOTATION_ANNOTATION_TYPE_GOAL"
//    else -> error("MusicListAnnotation.annotation_type $annotationType")
//}
//