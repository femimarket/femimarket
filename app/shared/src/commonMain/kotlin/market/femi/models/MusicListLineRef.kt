package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_KIND = 8
private const val OFF_HEADER_PAD = 10
private const val OFF_LYRICS_ID = 16
private const val OFF_TEXT = 24
private const val OFF_FROM_ID = 40
private const val OFF_SORT = 48
private const val OFF_PAD = 56

private const val LEN_TEXT = 16

const val MUSIC_LIST_LINE_RECORD_STRIDE = 64

const val MUSIC_LIST_LINE_OP_NONE: UByte = 0u
const val MUSIC_LIST_LINE_OP_EQ: UByte = 1u
const val MUSIC_LIST_LINE_OP_GT: UByte = 2u
const val MUSIC_LIST_LINE_OP_GTE: UByte = 3u
const val MUSIC_LIST_LINE_OP_LT: UByte = 4u
const val MUSIC_LIST_LINE_OP_LTE: UByte = 5u
const val MUSIC_LIST_LINE_OP_STARTS_WITH: UByte = 6u
const val MUSIC_LIST_LINE_OP_CONTAINS: UByte = 7u

const val MUSIC_LIST_LINE_FIELD_ID: UInt = 0u
const val MUSIC_LIST_LINE_FIELD_LYRICS_ID: UInt = 1u
const val MUSIC_LIST_LINE_FIELD_TEXT: UInt = 2u

@JvmInline
value class MusicListLineRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / MUSIC_LIST_LINE_RECORD_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * MUSIC_LIST_LINE_RECORD_STRIDE
    }

    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()

    fun kind(index: Int = 0, baseOffset: Int = 0): UShort = bytes.readShortLe(offsetOf(index, baseOffset) + OFF_KIND).toUShort()

    fun headerPad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_HEADER_PAD

    fun lyricsId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_LYRICS_ID).toULong()

    fun text(index: Int = 0, baseOffset: Int = 0): String = bytes.text(offsetOf(index, baseOffset) + OFF_TEXT, LEN_TEXT)

    fun fromId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_FROM_ID).toULong()

    fun sort(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_SORT).toULong()

    fun pad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PAD

    fun write(
        index: Int = 0,
        baseOffset: Int = 0,
        id: ULong = id(index, baseOffset),
        kind: UShort = kind(index, baseOffset),
        lyricsId: ULong = lyricsId(index, baseOffset),
        text: String = text(index, baseOffset),
        fromId: ULong = fromId(index, baseOffset),
        sort: ULong = sort(index, baseOffset),
    ) {
        val offset = offsetOf(index, baseOffset)
        bytes.writeLongLe(offset + OFF_ID, id.toLong())
        bytes.writeShortLe(offset + OFF_KIND, kind.toShort())
        bytes.writeLongLe(offset + OFF_LYRICS_ID, lyricsId.toLong())
        bytes.writeText(offset + OFF_TEXT, LEN_TEXT, text)
        bytes.writeLongLe(offset + OFF_FROM_ID, fromId.toLong())
        bytes.writeLongLe(offset + OFF_SORT, sort.toLong())
    }
}
