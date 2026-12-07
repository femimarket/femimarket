@file:OptIn(ExperimentalForeignApi::class)

package market.femi.ui

import io.github.vinceglb.filekit.FileKit
import io.github.vinceglb.filekit.filesDir
import io.github.vinceglb.filekit.path
import kotlinx.cinterop.ExperimentalForeignApi
import kotlinx.cinterop.addressOf
import kotlinx.cinterop.usePinned
import media.audio_engine_add_clip
import media.audio_engine_create
import media.audio_engine_destroy
import media.audio_engine_get_current_frame
import media.audio_engine_is_playing
import media.audio_engine_move_clip
import media.audio_engine_pause
import media.audio_engine_play
import media.audio_engine_remove_clip
import media.audio_engine_seek
import media.video_decoder_create
import media.video_decoder_current
import media.video_decoder_destroy
import media.video_decoder_prepare
import media.video_decoder_request

// The sound engine on iOS: audio_engine.c called straight through the "media" cinterop. `context` is the C engine.
actual class NativeAudioEngine actual constructor() {
    private val context = audio_engine_create()

    // The samples are pinned only for the call: the C engine copies them onto its own heap before it returns.
    actual fun addClip(handle: Int, startFrame: Long, samples: FloatArray, frameCount: Long): Boolean =
        if (samples.isEmpty()) false
        else samples.usePinned { pinned -> audio_engine_add_clip(context, handle, startFrame, pinned.addressOf(0), frameCount) }

    actual fun moveClip(handle: Int, newStartFrame: Long) = audio_engine_move_clip(context, handle, newStartFrame)

    actual fun removeClip(handle: Int) = audio_engine_remove_clip(context, handle)

    actual fun play() = audio_engine_play(context)

    actual fun pause() = audio_engine_pause(context)

    actual fun seekFrame(targetFrame: Long) = audio_engine_seek(context, targetFrame)

    actual fun currentFrame(): Long = audio_engine_get_current_frame(context)

    actual fun isPlaying(): Boolean = audio_engine_is_playing(context)

    actual fun release() = audio_engine_destroy(context)
}

// The mp4 decoder on iOS: video_decoder.h (VideoToolbox) through the "media" cinterop. The handle given to the UI is
// the decoder itself: VideoTexture's view takes the newest picture out of it and shows it with no copy, so the
// picture never crosses into Kotlin at all.
actual class NativeVideoDecoder actual constructor() {
    private val decoder = video_decoder_create()

    // The clip after the coming cut: the decoder opens it and decodes its first pictures aside, so the cut shows on
    // the refresh it falls on.
    actual fun prepareClip(assetId: String, localFrame: Long, sampleRate: Int) {
        video_decoder_prepare(decoder, "${FileKit.filesDir.path}/files/$assetId", localFrame, sampleRate)
    }

    actual fun decodeFrame(assetId: String, localFrame: Long, sampleRate: Int) {
        video_decoder_request(decoder, "${FileKit.filesDir.path}/files/$assetId", localFrame, sampleRate)
    }

    actual fun getCurrentTexture(): Any? =
        if (video_decoder_current(decoder, null, null, null, null, null, 0)) decoder else null

    actual fun release() = video_decoder_destroy(decoder)
}
