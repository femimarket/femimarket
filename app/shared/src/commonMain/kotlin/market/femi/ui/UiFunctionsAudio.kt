package market.femi.ui

import io.ktor.client.request.get
import kotlinx.datetime.plus

fun UiScope.functionAudioPlaying(): Any? = run.state.audio.isPlaying

fun UiScope.functionAudioPosition(): Any? = run.state.audio.positionSec

fun UiScope.functionAudioDuration(): Any? = run.state.audio.duration

fun UiScope.functionAudioFailed(): Any? = run.state.audio.failed
