package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_LYRICS = 0

private const val LEN_LYRICS = 2048

const val MUSIC_CREATE_LYRICS_STRIDE = 2048

@JvmInline
value class MusicCreateLyricsRef(val bytes: ByteArray) {

    companion object {
        operator fun invoke(): MusicCreateLyricsRef = MusicCreateLyricsRef(ByteArray(MUSIC_CREATE_LYRICS_STRIDE))
    }

    val lyrics: String get() = bytes.text(OFF_LYRICS, LEN_LYRICS)

    fun populate(lyrics: String) {
        bytes.writeText(OFF_LYRICS, LEN_LYRICS, lyrics)
    }
}
