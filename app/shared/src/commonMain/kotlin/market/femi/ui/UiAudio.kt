package market.femi.ui

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import io.github.kdroidfilter.composemediaplayer.audio.AudioPlayer
import io.github.kdroidfilter.composemediaplayer.audio.AudioPlayerState
import io.github.kdroidfilter.composemediaplayer.audio.ErrorListener

/** The sound's position in milliseconds where the platform reads it finer than the library does, else null. */
expect fun audioPositionMs(): Long?

/** One audio player, as a page's audio element: ComposeMediaPlayer's AudioPlayer, whose position and state `sync` reads each frame. */
class Audio(private val player: AudioPlayer = AudioPlayer()) {
    private var currentUrl: String? = null

    var positionSec by mutableStateOf(0.0)
    var isPlaying by mutableStateOf(false)
    var duration by mutableStateOf(0.0)
    var failed by mutableStateOf(false)

    init {
        player.setOnErrorListener(object : ErrorListener {
            override fun onError(message: String?) {
                failed = true
            }
        })
    }

    fun play(url: String) {
        failed = false
        if (url != currentUrl) player.play(url) else player.play()
        currentUrl = url
    }

    fun pause() = player.pause()

    fun seek(sec: Double) = player.seekTo((sec * 1000).toLong())

    fun sync() {
        player.currentDuration()?.let { duration = it / 1000.0 }
        positionSec = (audioPositionMs() ?: player.currentPosition() ?: 0L) / 1000.0
        isPlaying = player.currentPlayerState() == AudioPlayerState.PLAYING
    }
}
