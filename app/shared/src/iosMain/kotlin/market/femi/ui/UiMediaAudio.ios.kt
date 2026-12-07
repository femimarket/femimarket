@file:OptIn(ExperimentalForeignApi::class)

package market.femi.ui

import io.github.vinceglb.filekit.FileKit
import io.github.vinceglb.filekit.filesDir
import io.github.vinceglb.filekit.path
import kotlinx.cinterop.ExperimentalForeignApi
import kotlinx.cinterop.LongVar
import kotlinx.cinterop.addressOf
import kotlinx.cinterop.alloc
import kotlinx.cinterop.convert
import kotlinx.cinterop.memScoped
import kotlinx.cinterop.ptr
import kotlinx.cinterop.usePinned
import kotlinx.cinterop.value
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.IO
import kotlinx.coroutines.withContext
import media.audio_decode_file
import media.audio_decode_free
import platform.posix.memcpy

// On iOS: miniaudio's decoder in libmedia (audio_decode.c) reads wav, mp3 and flac. Decoding a whole song takes a
// moment, so it runs off the screen's thread. The C side hands back its own block of samples; they are copied once
// into the Kotlin array Timeline.addAudioClip takes, and the block is freed.
actual suspend fun mediaAudioDecode(name: String): FloatArray = withContext(Dispatchers.IO) {
    memScoped {
        val frameCount = alloc<LongVar>()
        val samples = audio_decode_file("${FileKit.filesDir.path}/files/$name", frameCount.ptr)
            ?: error("$name could not be decoded: a sound is a wav, mp3 or flac file")
        val decoded = FloatArray((frameCount.value * CHANNELS).toInt())
        if (decoded.isNotEmpty()) decoded.usePinned { pinned -> memcpy(pinned.addressOf(0), samples, (decoded.size * 4).convert()) }
        audio_decode_free(samples)
        decoded
    }
}
