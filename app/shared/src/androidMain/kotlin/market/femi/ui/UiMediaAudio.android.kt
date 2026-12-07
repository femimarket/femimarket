package market.femi.ui

import io.github.vinceglb.filekit.FileKit
import io.github.vinceglb.filekit.filesDir
import io.github.vinceglb.filekit.path
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

// The file is found as UiFiles.android.kt finds a name, and decoded by miniaudio inside libmedia.so, off the main
// thread as the file store's own reads are.
actual suspend fun mediaAudioDecode(name: String): FloatArray =
    withContext(Dispatchers.IO) {
        System.loadLibrary("media")
        mediaAudioDecodeNative("${FileKit.filesDir.path}/files/$name") ?: error("The sound $name can't be read. It has to be a wav, mp3 or flac file.")
    }

// In nativeInterop/media/audio_decode_jni.c. Null when the file is missing, is none of the three kinds, or is too long
// for one array.
private external fun mediaAudioDecodeNative(path: String): FloatArray?
