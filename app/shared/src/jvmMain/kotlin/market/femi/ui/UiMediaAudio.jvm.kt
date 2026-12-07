package market.femi.ui

import io.github.vinceglb.filekit.FileKit
import io.github.vinceglb.filekit.filesDir
import io.github.vinceglb.filekit.path
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

// On desktop: miniaudio's decoder in libmedia (audio_decode.c) reads wav, mp3 and flac. Decoding a whole song takes
// a moment, so it runs off the screen's thread.
actual suspend fun mediaAudioDecode(name: String): FloatArray = withContext(Dispatchers.IO) {
    MediaLibrary
    nativeAudioDecode("${FileKit.filesDir.path}/files/$name") ?: error("$name could not be decoded: a sound is a wav, mp3 or flac file")
}

private external fun nativeAudioDecode(path: String): FloatArray?
