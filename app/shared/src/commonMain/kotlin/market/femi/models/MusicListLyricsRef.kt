package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_KIND = 8
private const val OFF_LYRICS = 9

private const val LEN_LYRICS = 2048

const val MUSIC_LIST_LYRICS_RECORD_STRIDE = 2064

@JvmInline
value class MusicListLyricsRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / MUSIC_LIST_LYRICS_RECORD_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * MUSIC_LIST_LYRICS_RECORD_STRIDE
    }

    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()

    fun kind(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_KIND].toUByte()

    fun lyrics(index: Int = 0, baseOffset: Int = 0): String = bytes.text(offsetOf(index, baseOffset) + OFF_LYRICS, LEN_LYRICS)

    fun write(
        index: Int = 0,
        baseOffset: Int = 0,
        id: ULong = id(index, baseOffset),
        lyrics: String = lyrics(index, baseOffset),
    ) {
        val offset = offsetOf(index, baseOffset)
        bytes.writeLongLe(offset + OFF_ID, id.toLong())
        bytes.writeText(offset + OFF_LYRICS, LEN_LYRICS, lyrics)
    }
}
