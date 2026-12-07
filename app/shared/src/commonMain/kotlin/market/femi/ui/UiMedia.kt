package market.femi.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier

/** One timeline engine for the app, as there is one audio player: the sound engine that keeps the count, the
 *  timeline of clips, and the video engine that shows the picture under the count. `MediaSync` reads it each frame. */
class Media {
    val nativeAudioEngine = NativeAudioEngine()
    val timeline = Timeline(nativeAudioEngine)
    val audioEngine = AudioEngine(nativeAudioEngine)
    val videoEngine = VideoEngine(timeline, audioEngine)

    var currentFrame by mutableLongStateOf(0L)
    var isPlaying by mutableStateOf(false)
    var texture by mutableStateOf<Any?>(null)
    var refresh by mutableIntStateOf(0)
}

// On every screen refresh the video engine is asked for the picture under the count, and the count and the playing
// flag are read for the pages, as AudioSync reads the audio player. Nothing runs until a page has used the engine.
@Composable
fun MediaSync(state: State) {
    LaunchedEffect(Unit) {
        while (true) {
            withFrameNanos {}
            if (state.mediaLazy.isInitialized()) {
                state.media.texture = state.media.videoEngine.onScreenRefresh()
                state.media.currentFrame = state.media.audioEngine.currentFrame
                state.media.isPlaying = state.media.audioEngine.isPlaying
                state.media.refresh += 1
            }
        }
    }
}

// video_engine: the picture the video engine last gave, in the block's box.
@Composable
fun DrawVideoEngine(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    VideoTexture(scope.run.state.media.texture, scope.run.state.media.refresh, scope.modifier(block, modifier))
}

// timeline.add_audio_clip: the sound file `file` of this device's store, decoded whole and put on the timeline at
// `start_ms`. With `peaks_into`, the state of that name gets the sound's loudness as bytes, `peaks_per_second` of
// them a second, 0 to 255 each, the levels the `bars` part draws. With `duration_ms_into`, the state of that name gets
// how long the sound runs, in ms.
suspend fun UiScope.callTimelineAddAudioClip(args: Map<String, Any?>): Any? {
    val samples = mediaAudioDecode(text(args["file"]))
    if (args["peaks_into"] != null) {
        val samplesPerPeak = SAMPLE_RATE * CHANNELS / number(args["peaks_per_second"]).toInt()
        val peaks = ByteArray(samples.size / samplesPerPeak)
        for (peak in peaks.indices) {
            var loudest = 0f
            for (at in peak * samplesPerPeak until (peak + 1) * samplesPerPeak) if (kotlin.math.abs(samples[at]) > loudest) loudest = kotlin.math.abs(samples[at])
            peaks[peak] = minOf(255, (loudest * 255).toInt()).toByte()
        }
        run.values[text(args["peaks_into"])] = peaks
    }
    if (args["duration_ms_into"] != null) run.values[text(args["duration_ms_into"])] = (samples.size.toLong() / CHANNELS * 1000 / SAMPLE_RATE).toDouble()
    return run.state.media.timeline.addAudioClip(number(args["start_ms"]).toLong(), samples).toDouble()
}
