package market.femi.ui

import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asComposeImageBitmap
import io.github.vinceglb.filekit.FileKit
import io.github.vinceglb.filekit.filesDir
import io.github.vinceglb.filekit.path
import java.io.File
import org.jetbrains.skia.Bitmap
import org.jetbrains.skia.ColorAlphaType
import org.jetbrains.skia.ColorType
import org.jetbrains.skia.ImageInfo

// libmedia, the native half of the timeline engine (src/nativeInterop/media), loaded once. A packaged app that has
// it on java.library.path loads it from there; else it is inside the app's jar under /natives, where
// build_macos.sh puts it, and a library can only be loaded from a real file, so it is copied out to a temporary one
// first, as JNI libraries shipped in a jar are.
internal object MediaLibrary {
    init {
        try {
            System.loadLibrary("media")
        } catch (e: UnsatisfiedLinkError) {
            val name = System.mapLibraryName("media")
            val resource = MediaLibrary::class.java.getResourceAsStream("/natives/$name")
                ?: error("/natives/$name is not in the app: this build has no timeline engine for this computer")
            val extracted = File.createTempFile("media", name)
            extracted.deleteOnExit()
            resource.use { input -> extracted.outputStream().use { input.copyTo(it) } }
            System.load(extracted.absolutePath)
        }
    }
}

// The sound engine on desktop: audio_engine.c through audio_engine_jni.c. `pointer` is the C engine.
actual class NativeAudioEngine actual constructor() {
    init {
        MediaLibrary
    }

    private val pointer = nativeCreate()

    actual fun addClip(handle: Int, startFrame: Long, samples: FloatArray, frameCount: Long): Boolean =
        nativeAddClip(pointer, handle, startFrame, samples, frameCount)

    actual fun moveClip(handle: Int, newStartFrame: Long) = nativeMoveClip(pointer, handle, newStartFrame)

    actual fun removeClip(handle: Int) = nativeRemoveClip(pointer, handle)

    actual fun play() = nativePlay(pointer)

    actual fun pause() = nativePause(pointer)

    actual fun seekFrame(targetFrame: Long) = nativeSeekFrame(pointer, targetFrame)

    actual fun currentFrame(): Long = nativeCurrentFrame(pointer)

    actual fun isPlaying(): Boolean = nativeIsPlaying(pointer)

    actual fun release() = nativeDestroy(pointer)

    private external fun nativeCreate(): Long

    private external fun nativeDestroy(ptr: Long)

    private external fun nativeAddClip(ptr: Long, handle: Int, startFrame: Long, samples: FloatArray, frameCount: Long): Boolean

    private external fun nativeMoveClip(ptr: Long, handle: Int, newStartFrame: Long)

    private external fun nativeRemoveClip(ptr: Long, handle: Int)

    private external fun nativePlay(ptr: Long)

    private external fun nativePause(ptr: Long)

    private external fun nativeSeekFrame(ptr: Long, targetFrame: Long)

    private external fun nativeCurrentFrame(ptr: Long): Long

    private external fun nativeIsPlaying(ptr: Long): Boolean
}

// The mp4 decoder on desktop: video_decoder.h through media_jni.c. Compose desktop draws with Skia and has no public
// way to draw a texture another library made, so the handle given to the UI is a Skia bitmap: the decoder copies its
// newest picture straight into the bitmap's own memory, which sits outside the JVM's heap, so no frame is ever a
// Kotlin array. It is how the app's player library (ComposeMediaPlayer) shows video on desktop.
actual class NativeVideoDecoder actual constructor() {
    init {
        MediaLibrary
    }

    private val pointer = nativeCreate()

    // The newest picture's width and height, as nativeCurrent writes them.
    private val size = IntArray(2)

    // Two bitmaps filled in turn, so a new picture never lands in the one the screen is drawing, and the UI gets a
    // different handle whenever the picture changes, which is what makes Compose draw again.
    private val bitmaps = arrayOfNulls<Bitmap>(2)
    private val images = arrayOfNulls<ImageBitmap>(2)
    private var shown = 1
    private var shownSerial = -1L

    // The clip after the coming cut: the decoder opens it and decodes its first pictures aside, so the cut shows on
    // the refresh it falls on.
    actual fun prepareClip(assetId: String, localFrame: Long, sampleRate: Int) {
        nativePrepare(pointer, "${FileKit.filesDir.path}/files/$assetId", localFrame, sampleRate)
    }

    actual fun decodeFrame(assetId: String, localFrame: Long, sampleRate: Int) {
        nativeRequest(pointer, "${FileKit.filesDir.path}/files/$assetId", localFrame, sampleRate)
    }

    actual fun getCurrentTexture(): Any? {
        val serial = nativeCurrent(pointer, size)
        if (serial < 0) return null
        if (serial == shownSerial) return images[shown]
        val next = 1 - shown
        val held = bitmaps[next]
        if (held == null || held.width != size[0] || held.height != size[1]) {
            val bitmap = Bitmap()
            bitmap.allocPixels(ImageInfo(size[0], size[1], ColorType.BGRA_8888, ColorAlphaType.OPAQUE))
            bitmaps[next] = bitmap
            images[next] = bitmap.asComposeImageBitmap()
        }
        val pixels = bitmaps[next]?.peekPixels()
        val copied = if (pixels == null) -1L else nativeCopyCurrent(pointer, pixels.addr, pixels.rowBytes, size[0], size[1])
        // A picture of another size arrived between the two calls: the one on screen stays for this refresh.
        if (copied < 0) return if (shownSerial < 0) null else images[shown]
        bitmaps[next]?.notifyPixelsChanged()
        shown = next
        shownSerial = copied
        return images[next]
    }

    actual fun release() = nativeDestroy(pointer)

    private external fun nativeCreate(): Long

    private external fun nativeDestroy(ptr: Long)

    private external fun nativePrepare(ptr: Long, path: String, localFrame: Long, sampleRate: Int)

    private external fun nativeRequest(ptr: Long, path: String, localFrame: Long, sampleRate: Int)

    private external fun nativeCurrent(ptr: Long, size: IntArray): Long

    private external fun nativeCopyCurrent(ptr: Long, address: Long, rowBytes: Int, width: Int, height: Int): Long
}
