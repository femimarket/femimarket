package market.femi.ui

import android.graphics.SurfaceTexture
import android.media.MediaCodec
import android.media.MediaCodecList
import android.media.MediaExtractor
import android.media.MediaFormat
import android.opengl.EGL14
import android.opengl.EGLConfig
import android.opengl.EGLExt
import android.opengl.GLES11Ext
import android.opengl.GLES20
import android.os.Build
import android.os.Handler
import android.os.HandlerThread
import android.view.Surface
import co.touchlab.kermit.Logger
import io.github.vinceglb.filekit.FileKit
import io.github.vinceglb.filekit.filesDir
import io.github.vinceglb.filekit.path
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.util.concurrent.Semaphore
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicLongArray
import java.util.concurrent.atomic.AtomicReferenceArray
import java.util.concurrent.locks.ReentrantLock
import kotlin.concurrent.thread

// The C sound engine (nativeInterop/media/audio_engine.c) through its JNI bridge (audio_engine_jni.c), both inside
// libmedia.so, which nativeInterop/media/build_android.sh builds into androidMain/jniLibs. `ptr` is the engine the C
// side made; every call hands it back.
actual class NativeAudioEngine actual constructor() {
    private var ptr = nativeCreate()

    actual fun addClip(handle: Int, startFrame: Long, samples: FloatArray, frameCount: Long): Boolean =
        nativeAddClip(ptr, handle, startFrame, samples, frameCount)

    actual fun moveClip(handle: Int, newStartFrame: Long) = nativeMoveClip(ptr, handle, newStartFrame)

    actual fun removeClip(handle: Int) = nativeRemoveClip(ptr, handle)

    actual fun play() = nativePlay(ptr)

    actual fun pause() = nativePause(ptr)

    actual fun seekFrame(targetFrame: Long) = nativeSeekFrame(ptr, targetFrame)

    actual fun currentFrame(): Long = nativeCurrentFrame(ptr)

    actual fun isPlaying(): Boolean = nativeIsPlaying(ptr)

    // The C side answers every call on a null engine by doing nothing, so a call after release is harmless.
    actual fun release() {
        nativeDestroy(ptr)
        ptr = 0
    }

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

    companion object {
        init {
            System.loadLibrary("media")
        }
    }
}

// Decoded pictures kept for the clip being shown: enough for the frames H.264 hands back out of order, a short step
// back, and the ones ahead. The same numbers as the Mac and iPhone decoder (video_decoder_apple.m).
const val KEPT_PICTURES = 16

// Frames decoded past the one asked for.
const val DECODED_AHEAD = 6

// On the way from a keyframe to a far frame, only this many frames before it are kept as pictures.
const val KEPT_BEFORE_TARGET = 7

// Pictures held for the clip made ready ahead of a cut: its first one and the ones decoded ahead of it.
const val READY_PICTURES = DECODED_AHEAD + 1

// One picture a SurfaceTexture of the decoder holds: the file, the frame's time in it and the time of the frame
// after it, both in microseconds, and the picture's shape, for fitting it.
class NativeVideoPicture(val assetId: String, val timeUs: Long, val nextTimeUs: Long, val width: Int, val height: Int)

// What NativeVideoDecoder.getCurrentTexture() hands the UI layer on Android: the two SurfaceTextures the decoder
// draws its pictures into, which VideoTexture's two TextureViews adopt, so a picture goes from the decoder to the
// screen without leaving the GPU. With them, the picture each one holds now, which of the two is the one to show,
// and how many bytes of GPU memory each lane's kept pictures take now.
class NativeVideoTexture(val surfaceTextures: List<SurfaceTexture>) {
    val pictures = AtomicReferenceArray<NativeVideoPicture?>(2)

    val keptBytes = AtomicLongArray(2)

    @Volatile var front = 0
}

// Android's decoder: MediaExtractor reads the mp4's frames and MediaCodec, the device's hardware decoder, decodes
// them. A picture MediaCodec puts on a Surface can be shown once, so to keep the last pictures, as every platform's
// decoder here does, each decoded picture is first copied into a GPU texture of its own, and the one asked for is
// drawn from its texture onto the Surface the screen shows: decoder to SurfaceTexture to OpenGL texture to Surface,
// the pipeline Grafika shows and Media3's frame processing uses. A request for a picture that is kept is answered
// with that one draw and no decoding.
//
// There are two such lanes, each with its own thread, file, codec, OpenGL context and Surface: one shows the clip
// under the playhead, and the other gets the next clip's first pictures ready before its cut, as Media3's ExoPlayer
// pre-warms a second decoder for the next item. At the cut the lanes change places, so the next clip's picture is
// already in its view. decodeFrame and prepareClip only leave the newest target for a lane's thread, so they never
// wait; a target a thread has not reached when a newer one arrives is dropped.
actual class NativeVideoDecoder actual constructor() {
    // SurfaceTextures no GL context owns yet, which is what TextureView.setSurfaceTexture takes: from API 26 the
    // constructor made for that; before it, texture name 0 detached at once, as Flutter's engine makes its own.
    private val surfaceTextures =
        List(2) {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) SurfaceTexture(false)
            else SurfaceTexture(0).also { made -> made.detachFromGLContext() }
        }
    private val surfaces = surfaceTextures.map { Surface(it) }
    private val texture = NativeVideoTexture(surfaceTextures)

    // Each lane's newest target, whether prepareClip gave it, which lane the newest decodeFrame went to, and whether
    // release was called: written by the callers, read by the lanes' threads.
    private val lock = ReentrantLock()
    private val changed = lock.newCondition()
    private val laneAssetIds = arrayOf("", "")
    private val laneUs = longArrayOf(-1L, -1L)
    private val lanePrepared = booleanArrayOf(false, false)
    private var showLane = 0
    private var released = false

    // Where Android says a codec's picture has reached a lane's texture: a thread of its own, so the word never
    // waits behind the screen's own work.
    private val arrivals = HandlerThread("NativeVideoDecoder arrivals").also { it.start() }

    private val decoding =
        List(2) { lane ->
            thread(name = "NativeVideoDecoder $lane") {
                // This lane's OpenGL: a context of its own. Until the first file is open it draws onto a one-pixel
                // surface of its own; the lane's Surface is taken once a clip's size is known, so its first
                // picture already has that size.
                val display = EGL14.eglGetDisplay(EGL14.EGL_DEFAULT_DISPLAY)
                val version = IntArray(2)
                EGL14.eglInitialize(display, version, 0, version, 1)
                val configs = arrayOfNulls<EGLConfig>(1)
                val configCount = IntArray(1)
                EGL14.eglChooseConfig(
                    display,
                    intArrayOf(EGL14.EGL_RED_SIZE, 8, EGL14.EGL_GREEN_SIZE, 8, EGL14.EGL_BLUE_SIZE, 8, EGL14.EGL_ALPHA_SIZE, 8, EGL14.EGL_RENDERABLE_TYPE, EGL14.EGL_OPENGL_ES2_BIT, EGL14.EGL_SURFACE_TYPE, EGL14.EGL_WINDOW_BIT or EGL14.EGL_PBUFFER_BIT, EGL14.EGL_NONE),
                    0, configs, 0, 1, configCount, 0,
                )
                val context = EGL14.eglCreateContext(display, configs[0], EGL14.EGL_NO_CONTEXT, intArrayOf(EGL14.EGL_CONTEXT_CLIENT_VERSION, 2, EGL14.EGL_NONE), 0)
                val onePixel = EGL14.eglCreatePbufferSurface(display, configs[0], intArrayOf(EGL14.EGL_WIDTH, 1, EGL14.EGL_HEIGHT, 1, EGL14.EGL_NONE), 0)
                if (!EGL14.eglMakeCurrent(display, onePixel, onePixel, context)) {
                    Logger.e { "[NativeVideoDecoder] lane $lane has no OpenGL to draw with: EGL error ${EGL14.eglGetError()}" }
                    return@thread
                }
                var window = EGL14.EGL_NO_SURFACE

                // Two programs that draw one picture over the whole target: the first reads the codec's picture
                // (an external texture), the second a kept one. `turn` is the SurfaceTexture's own matrix, which
                // stands a codec's picture the right way up.
                val programs = IntArray(2)
                val turnPlaces = IntArray(2)
                for (which in 0 until 2) {
                    val vertex = GLES20.glCreateShader(GLES20.GL_VERTEX_SHADER)
                    GLES20.glShaderSource(vertex, "attribute vec4 corner; attribute vec4 place; uniform mat4 turn; varying vec2 at; void main() { gl_Position = corner; at = (turn * place).xy; }")
                    GLES20.glCompileShader(vertex)
                    val fragment = GLES20.glCreateShader(GLES20.GL_FRAGMENT_SHADER)
                    GLES20.glShaderSource(
                        fragment,
                        if (which == 0) "#extension GL_OES_EGL_image_external : require\nprecision mediump float; varying vec2 at; uniform samplerExternalOES picture; void main() { gl_FragColor = texture2D(picture, at); }"
                        else "precision mediump float; varying vec2 at; uniform sampler2D picture; void main() { gl_FragColor = texture2D(picture, at); }",
                    )
                    GLES20.glCompileShader(fragment)
                    programs[which] = GLES20.glCreateProgram()
                    GLES20.glAttachShader(programs[which], vertex)
                    GLES20.glAttachShader(programs[which], fragment)
                    GLES20.glBindAttribLocation(programs[which], 0, "corner")
                    GLES20.glBindAttribLocation(programs[which], 1, "place")
                    GLES20.glLinkProgram(programs[which])
                    turnPlaces[which] = GLES20.glGetUniformLocation(programs[which], "turn")
                }
                // The four corners of the target, each with its place in the picture.
                val corners = ByteBuffer.allocateDirect(64).order(ByteOrder.nativeOrder()).asFloatBuffer()
                corners.put(floatArrayOf(-1f, -1f, 0f, 0f, 1f, -1f, 1f, 0f, -1f, 1f, 0f, 1f, 1f, 1f, 1f, 1f))
                corners.position(0)
                GLES20.glVertexAttribPointer(0, 2, GLES20.GL_FLOAT, false, 16, corners)
                corners.position(2)
                GLES20.glVertexAttribPointer(1, 2, GLES20.GL_FLOAT, false, 16, corners)
                GLES20.glEnableVertexAttribArray(0)
                GLES20.glEnableVertexAttribArray(1)
                val straight = floatArrayOf(1f, 0f, 0f, 0f, 0f, 1f, 0f, 0f, 0f, 0f, 1f, 0f, 0f, 0f, 0f, 1f)
                val turn = FloatArray(16)
                val names = IntArray(1)
                // Where the codec puts each picture: a SurfaceTexture over an external texture of this context.
                GLES20.glGenTextures(1, names, 0)
                val codecTexture = names[0]
                GLES20.glBindTexture(GLES11Ext.GL_TEXTURE_EXTERNAL_OES, codecTexture)
                GLES20.glTexParameteri(GLES11Ext.GL_TEXTURE_EXTERNAL_OES, GLES20.GL_TEXTURE_MIN_FILTER, GLES20.GL_LINEAR)
                GLES20.glTexParameteri(GLES11Ext.GL_TEXTURE_EXTERNAL_OES, GLES20.GL_TEXTURE_MAG_FILTER, GLES20.GL_LINEAR)
                GLES20.glTexParameteri(GLES11Ext.GL_TEXTURE_EXTERNAL_OES, GLES20.GL_TEXTURE_WRAP_S, GLES20.GL_CLAMP_TO_EDGE)
                GLES20.glTexParameteri(GLES11Ext.GL_TEXTURE_EXTERNAL_OES, GLES20.GL_TEXTURE_WRAP_T, GLES20.GL_CLAMP_TO_EDGE)
                val codecSurfaceTexture = SurfaceTexture(codecTexture)
                val arrived = Semaphore(0)
                codecSurfaceTexture.setOnFrameAvailableListener({ arrived.release() }, Handler(arrivals.looper))
                val codecSurface = Surface(codecSurfaceTexture)
                // The framebuffer a kept picture's texture is drawn into.
                GLES20.glGenFramebuffers(1, names, 0)
                val copying = names[0]
                // The kept pictures: each one's time in the file (-1 for none) and its texture (0 until made), all
                // made at one size.
                val keptTimes = LongArray(KEPT_PICTURES) { -1L }
                val keptTextures = IntArray(KEPT_PICTURES)
                var keptMade = 0
                var keptWidth = 0
                var keptHeight = 0
                val drawnSize = IntArray(2)

                var extractor: MediaExtractor? = null
                var codec: MediaCodec? = null
                // What the codec was made for: it is kept for the next file when that file's are the same.
                var codecMime = ""
                var codecWidth = 0
                var codecHeight = 0
                var codecHeaders = emptyList<List<Byte>?>()
                // The open file: every frame's time, ascending, the times of its keyframes, ascending, and its
                // picture's shape on screen.
                var openAssetId = ""
                var frameTimes = LongArray(0)
                var keyframeTimes = LongArray(0)
                var openWidth = 0
                var openHeight = 0
                // Where the decoding stands since the last seek: the time of the last frame taken out of the codec,
                // the time of the last keyframe put into it, whether anything was put in, and whether either end
                // was reached.
                var decodedUs = -1L
                var fedKeyframeUs = -1L
                var queuedSinceFlush = false
                var mustFlush = false
                var outputSeen = false
                var inputEnded = false
                var outputEnded = false
                // The last target fully dealt with (its picture is on the Surface, or it was given up on), and
                // that picture's place among the file's frames, -1 when given up on.
                var doneAssetId = ""
                var doneUs = -1L
                var doneFrame = -1
                val info = MediaCodec.BufferInfo()

                while (true) {
                    var assetId: String
                    var us: Long
                    var showing: Boolean
                    var left: Boolean
                    // Past the picture asked for, a few more are decoded and kept, while decoding stands at or
                    // after it.
                    val aheadUs = if (doneFrame < 0 || openAssetId != doneAssetId) -1L else frameTimes[minOf(doneFrame + DECODED_AHEAD, frameTimes.size - 1)]
                    val decodesAhead = codec != null && doneFrame >= 0 && openAssetId == doneAssetId && !outputEnded && decodedUs >= frameTimes[doneFrame] && decodedUs < aheadUs
                    lock.lock()
                    try {
                        // Nothing to do while this lane's newest target is dealt with, the pictures ahead of it are
                        // kept, and a lane the playhead has left has let its pictures go.
                        while (!released && laneAssetIds[lane] == doneAssetId && laneUs[lane] == doneUs &&
                            !(showLane != lane && !lanePrepared[lane] && keptMade > 0) && !((showLane == lane || lanePrepared[lane]) && decodesAhead)
                        ) changed.await()
                        if (released) break
                        assetId = laneAssetIds[lane]
                        us = laneUs[lane]
                        showing = showLane == lane
                        left = showLane != lane && !lanePrepared[lane]
                    } finally {
                        lock.unlock()
                    }
                    if (left) {
                        // The playhead cut away from this lane's clip: its pictures go, as the clip before's go on
                        // every platform. Its file and codec stay open, so going back over the cut opens nothing.
                        GLES20.glDeleteTextures(KEPT_PICTURES, keptTextures, 0)
                        for (place in 0 until KEPT_PICTURES) {
                            keptTextures[place] = 0
                            keptTimes[place] = -1L
                        }
                        keptMade = 0
                        texture.keptBytes.set(lane, 0L)
                        doneAssetId = assetId
                        doneUs = us
                        doneFrame = -1
                        continue
                    }
                    val wanted = !(assetId == doneAssetId && us == doneUs)
                    // How many pictures this lane may keep: the clip being shown, or a clip made ready ahead.
                    val places = if (showing) KEPT_PICTURES else READY_PICTURES
                    try {
                        var wantedFrameUs = -1L
                        // The earliest frame worth keeping on the way to the one asked for.
                        var keptFromUs = -1L
                        if (wanted) {
                            if (assetId != openAssetId) {
                                // Another file, in place of the open one. Its frame times are read once, so the
                                // frame a time falls in is known exactly before anything is decoded.
                                extractor?.release()
                                openAssetId = ""
                                val opened = MediaExtractor()
                                extractor = opened
                                opened.setDataSource("${FileKit.filesDir.path}/files/$assetId")
                                var track = -1
                                for (index in 0 until opened.trackCount) {
                                    if (track < 0 && (opened.getTrackFormat(index).getString(MediaFormat.KEY_MIME) ?: "").startsWith("video/")) track = index
                                }
                                if (track < 0) error("$assetId holds no video")
                                opened.selectTrack(track)
                                val times = ArrayList<Long>()
                                val keyframes = ArrayList<Long>()
                                while (opened.sampleTime >= 0) {
                                    times.add(opened.sampleTime)
                                    if (opened.sampleFlags and MediaExtractor.SAMPLE_FLAG_SYNC != 0) keyframes.add(opened.sampleTime)
                                    opened.advance()
                                }
                                if (keyframes.isEmpty()) error("$assetId holds no keyframe")
                                opened.seekTo(keyframes[0], MediaExtractor.SEEK_TO_PREVIOUS_SYNC)
                                val format = opened.getTrackFormat(track)
                                val mime = format.getString(MediaFormat.KEY_MIME) ?: ""
                                val width = format.getInteger(MediaFormat.KEY_WIDTH)
                                val height = format.getInteger(MediaFormat.KEY_HEIGHT)
                                // The codec's headers (for H.264 its SPS and PPS), copied out so two files' can be compared.
                                val headers = listOf("csd-0", "csd-1", "csd-2").map { key -> format.getByteBuffer(key)?.duplicate()?.let { buffer -> ByteArray(buffer.remaining()).also { bytes -> buffer.get(bytes) }.toList() } }
                                // The codec is kept when the new file is the same kind of video with the same
                                // headers, as ExoPlayer keeps its codec across items; else a new one is made for
                                // this file.
                                val kept = codec
                                if (kept != null && mime == codecMime && width == codecWidth && height == codecHeight && headers == codecHeaders) {
                                    mustFlush = true
                                } else {
                                    kept?.release()
                                    codec = null
                                    // The decoder is the one the device names for this very format, which is
                                    // Android's own advice over asking for any decoder of the kind.
                                    val made = MediaCodec.createByCodecName(MediaCodecList(MediaCodecList.REGULAR_CODECS).findDecoderForFormat(format) ?: error("this device has no decoder for $assetId"))
                                    // A scrub decodes every frame from the keyframe to the target, so its delay
                                    // is how fast the decoder runs. Left alone, a phone runs its decoder at the
                                    // clip's own frame rate. Media3's scrubbing mode raises the codec's operating
                                    // rate so it runs as fast as it can; priority 0 is MediaFormat's "real time";
                                    // low latency asks for each picture as soon as it is decoded.
                                    format.setInteger(MediaFormat.KEY_OPERATING_RATE, Short.MAX_VALUE.toInt())
                                    format.setInteger(MediaFormat.KEY_PRIORITY, 0)
                                    if (Build.VERSION.SDK_INT >= 30) format.setInteger(MediaFormat.KEY_LOW_LATENCY, 1)
                                    // Every picture sent to the texture must reach it, so the codec is told not
                                    // to drop one for a newer one, as Media3's Transformer tells its decoders.
                                    format.setInteger("allow-frame-drop", 0)
                                    made.configure(format, codecSurface, null, 0)
                                    made.start()
                                    codec = made
                                    codecMime = mime
                                    codecWidth = width
                                    codecHeight = height
                                    codecHeaders = headers
                                    queuedSinceFlush = false
                                    mustFlush = false
                                    outputSeen = false
                                }
                                openAssetId = assetId
                                frameTimes = times.sorted().toLongArray()
                                keyframeTimes = keyframes.sorted().toLongArray()
                                decodedUs = -1L
                                fedKeyframeUs = -1L
                                inputEnded = false
                                outputEnded = false
                                // A picture filmed sideways is turned by the codec, so its shape on screen has the
                                // sides swapped.
                                val turned = format.containsKey(MediaFormat.KEY_ROTATION) && format.getInteger(MediaFormat.KEY_ROTATION) % 180 != 0
                                openWidth = if (turned) height else width
                                openHeight = if (turned) width else height
                                // The pictures kept were the file before's. Their textures stay for this file's
                                // when it has the same shape, and go when it has another.
                                for (place in 0 until KEPT_PICTURES) keptTimes[place] = -1L
                                if (keptMade > 0 && (keptWidth != openWidth || keptHeight != openHeight)) {
                                    GLES20.glDeleteTextures(KEPT_PICTURES, keptTextures, 0)
                                    for (place in 0 until KEPT_PICTURES) keptTextures[place] = 0
                                    keptMade = 0
                                    texture.keptBytes.set(lane, 0L)
                                }
                                keptWidth = openWidth
                                keptHeight = openHeight
                                // The Surface the screen shows takes pictures of the clip's own size. Swap
                                // interval 0 lets a picture be put on it without waiting for the screen to take
                                // the one before.
                                surfaceTextures[lane].setDefaultBufferSize(openWidth, openHeight)
                                if (window == EGL14.EGL_NO_SURFACE) {
                                    window = EGL14.eglCreateWindowSurface(display, configs[0], surfaces[lane], intArrayOf(EGL14.EGL_NONE), 0)
                                    if (!EGL14.eglMakeCurrent(display, window, window, context)) error("the lane's Surface cannot be drawn on: EGL error ${EGL14.eglGetError()}")
                                    EGL14.eglSwapInterval(display, 0)
                                }
                            }
                            // The picture wanted: the last frame whose time is at or before the target, the first
                            // frame when the target is before it.
                            val found = frameTimes.binarySearch(us)
                            val frame = if (found >= 0) found else maxOf(0, -found - 2)
                            wantedFrameUs = frameTimes[frame]
                            keptFromUs = frameTimes[maxOf(0, frame - (if (showing) KEPT_BEFORE_TARGET else 0))]
                            var keptPlace = -1
                            for (place in 0 until KEPT_PICTURES) if (keptTimes[place] == wantedFrameUs) keptPlace = place
                            val held = texture.pictures.get(lane)
                            if (held != null && held.assetId == openAssetId && held.timeUs == wantedFrameUs) {
                                doneAssetId = assetId
                                doneUs = us
                                doneFrame = frame
                                lock.lock()
                                try {
                                    if (showLane == lane) texture.front = lane
                                } finally {
                                    lock.unlock()
                                }
                            } else if (keptPlace >= 0) {
                                // The picture is kept: it is drawn from its texture onto the Surface the screen
                                // shows, with its own time on it, and nothing is decoded.
                                GLES20.glBindFramebuffer(GLES20.GL_FRAMEBUFFER, 0)
                                EGL14.eglQuerySurface(display, window, EGL14.EGL_WIDTH, drawnSize, 0)
                                EGL14.eglQuerySurface(display, window, EGL14.EGL_HEIGHT, drawnSize, 1)
                                GLES20.glViewport(0, 0, drawnSize[0], drawnSize[1])
                                GLES20.glUseProgram(programs[1])
                                GLES20.glUniformMatrix4fv(turnPlaces[1], 1, false, straight, 0)
                                GLES20.glBindTexture(GLES20.GL_TEXTURE_2D, keptTextures[keptPlace])
                                GLES20.glDrawArrays(GLES20.GL_TRIANGLE_STRIP, 0, 4)
                                EGLExt.eglPresentationTimeANDROID(display, window, wantedFrameUs * 1000)
                                if (!EGL14.eglSwapBuffers(display, window)) error("the picture could not be put on the Surface: EGL error ${EGL14.eglGetError()}")
                                texture.pictures.set(lane, NativeVideoPicture(openAssetId, wantedFrameUs, if (frame + 1 < frameTimes.size) frameTimes[frame + 1] else Long.MAX_VALUE, openWidth, openHeight))
                                doneAssetId = assetId
                                doneUs = us
                                doneFrame = frame
                                // The lane the playhead's clip is on comes to the front once its picture is
                                // there; the lane of a clip made ready ahead stays behind until its cut.
                                lock.lock()
                                try {
                                    if (showLane == lane) texture.front = lane
                                } finally {
                                    lock.unlock()
                                }
                            } else {
                                val foundKeyframe = keyframeTimes.binarySearch(wantedFrameUs)
                                val keyframeUs = keyframeTimes[if (foundKeyframe >= 0) foundKeyframe else maxOf(0, -foundKeyframe - 2)]
                                // Decoding goes on forward from where it stands when the frame is ahead. It starts
                                // again from the frame's keyframe when the frame is behind, or when that keyframe
                                // is ahead and frames nobody asked for sit before it; the pictures kept from where
                                // it stood then go, since the new ones are earlier in time.
                                if (outputEnded || wantedFrameUs <= decodedUs || (keyframeUs > fedKeyframeUs && extractor!!.sampleTime != keyframeUs)) {
                                    extractor!!.seekTo(keyframeUs, MediaExtractor.SEEK_TO_PREVIOUS_SYNC)
                                    mustFlush = true
                                    decodedUs = -1L
                                    fedKeyframeUs = -1L
                                    inputEnded = false
                                    outputEnded = false
                                    for (place in 0 until KEPT_PICTURES) keptTimes[place] = -1L
                                }
                            }
                        }
                        val running = codec
                        val reading = extractor
                        if (running != null && reading != null && ((wanted && !(doneAssetId == assetId && doneUs == us)) || (!wanted && decodesAhead))) {
                            // What the codec holds from before a seek or from the file before is thrown away. A
                            // codec flushed before it gave its first frame has lost its headers too, so they are
                            // sent again, as MediaCodec's own notes ask.
                            if (mustFlush) {
                                var resent = false
                                if (queuedSinceFlush) {
                                    running.flush()
                                    if (!outputSeen) {
                                        for (header in codecHeaders) if (header != null) {
                                            val input = running.dequeueInputBuffer(10_000)
                                            if (input < 0) error("the codec took no headers after its flush")
                                            running.getInputBuffer(input)!!.put(header.toByteArray())
                                            running.queueInputBuffer(input, 0, header.size, 0, MediaCodec.BUFFER_FLAG_CODEC_CONFIG)
                                            resent = true
                                        }
                                    }
                                }
                                queuedSinceFlush = resent
                                mustFlush = false
                            }
                            // One frame of the file into the codec, when it takes one.
                            if (!inputEnded) {
                                val input = running.dequeueInputBuffer(0)
                                if (input >= 0) {
                                    val size = reading.readSampleData(running.getInputBuffer(input)!!, 0)
                                    if (size < 0) {
                                        running.queueInputBuffer(input, 0, 0, 0, MediaCodec.BUFFER_FLAG_END_OF_STREAM)
                                        inputEnded = true
                                    } else {
                                        if (reading.sampleFlags and MediaExtractor.SAMPLE_FLAG_SYNC != 0) fedKeyframeUs = reading.sampleTime
                                        running.queueInputBuffer(input, 0, size, reading.sampleTime, 0)
                                        reading.advance()
                                    }
                                    queuedSinceFlush = true
                                }
                            }
                            // One decoded frame out of the codec. A frame far before the one asked for is only
                            // needed by the codec and is dropped; any other is kept as a picture.
                            val output = running.dequeueOutputBuffer(info, 2_000)
                            if (output >= 0 || output == MediaCodec.INFO_OUTPUT_FORMAT_CHANGED) outputSeen = true
                            if (output >= 0) {
                                val ended = info.flags and MediaCodec.BUFFER_FLAG_END_OF_STREAM != 0
                                val isFrame = !ended || info.presentationTimeUs > decodedUs
                                val keeps = isFrame && info.presentationTimeUs >= keptFromUs
                                if (keeps) arrived.drainPermits()
                                running.releaseOutputBuffer(output, keeps)
                                if (keeps) {
                                    // The codec's picture is on its SurfaceTexture once Android says it arrived;
                                    // it is then taken into the external texture and drawn into a texture of its
                                    // own: the place that holds this frame already, else an empty one, else the
                                    // place of the picture shown earliest, which playing forward needs least.
                                    if (!arrived.tryAcquire(1, TimeUnit.SECONDS)) error("a decoded picture never reached the texture")
                                    codecSurfaceTexture.updateTexImage()
                                    codecSurfaceTexture.getTransformMatrix(turn)
                                    var place = -1
                                    for (at in 0 until places) if (keptTimes[at] == info.presentationTimeUs) place = at
                                    for (at in 0 until places) if (place < 0 && keptTimes[at] < 0) place = at
                                    if (place < 0) {
                                        place = 0
                                        for (at in 1 until places) if (keptTimes[at] < keptTimes[place]) place = at
                                    }
                                    if (keptTextures[place] == 0) {
                                        GLES20.glGenTextures(1, names, 0)
                                        keptTextures[place] = names[0]
                                        GLES20.glBindTexture(GLES20.GL_TEXTURE_2D, keptTextures[place])
                                        GLES20.glTexImage2D(GLES20.GL_TEXTURE_2D, 0, GLES20.GL_RGBA, keptWidth, keptHeight, 0, GLES20.GL_RGBA, GLES20.GL_UNSIGNED_BYTE, null)
                                        GLES20.glTexParameteri(GLES20.GL_TEXTURE_2D, GLES20.GL_TEXTURE_MIN_FILTER, GLES20.GL_LINEAR)
                                        GLES20.glTexParameteri(GLES20.GL_TEXTURE_2D, GLES20.GL_TEXTURE_MAG_FILTER, GLES20.GL_LINEAR)
                                        GLES20.glTexParameteri(GLES20.GL_TEXTURE_2D, GLES20.GL_TEXTURE_WRAP_S, GLES20.GL_CLAMP_TO_EDGE)
                                        GLES20.glTexParameteri(GLES20.GL_TEXTURE_2D, GLES20.GL_TEXTURE_WRAP_T, GLES20.GL_CLAMP_TO_EDGE)
                                        keptMade += 1
                                        texture.keptBytes.set(lane, keptMade * keptWidth * keptHeight * 4L)
                                    }
                                    GLES20.glBindFramebuffer(GLES20.GL_FRAMEBUFFER, copying)
                                    GLES20.glFramebufferTexture2D(GLES20.GL_FRAMEBUFFER, GLES20.GL_COLOR_ATTACHMENT0, GLES20.GL_TEXTURE_2D, keptTextures[place], 0)
                                    GLES20.glViewport(0, 0, keptWidth, keptHeight)
                                    GLES20.glUseProgram(programs[0])
                                    GLES20.glUniformMatrix4fv(turnPlaces[0], 1, false, turn, 0)
                                    GLES20.glBindTexture(GLES11Ext.GL_TEXTURE_EXTERNAL_OES, codecTexture)
                                    GLES20.glDrawArrays(GLES20.GL_TRIANGLE_STRIP, 0, 4)
                                    keptTimes[place] = info.presentationTimeUs
                                }
                                if (isFrame) decodedUs = info.presentationTimeUs
                                if (ended) outputEnded = true
                                // Given up on: the codec went past the frame asked for, or ended, without giving
                                // it, and the picture before stays. A frame it did give is found among the kept
                                // ones on the next turn and drawn from there.
                                if (wanted && (ended || decodedUs >= wantedFrameUs) && !(keeps && info.presentationTimeUs == wantedFrameUs)) {
                                    doneAssetId = assetId
                                    doneUs = us
                                    doneFrame = -1
                                }
                            }
                        }
                    } catch (e: Exception) {
                        // A file that cannot be read or a codec that failed: the picture before stays, this target
                        // is given up on, and the next one starts from a closed file.
                        Logger.e(e) { "[NativeVideoDecoder] $assetId: ${e.message}" }
                        try {
                            codec?.release()
                        } catch (_: Exception) {
                        }
                        extractor?.release()
                        codec = null
                        extractor = null
                        openAssetId = ""
                        doneAssetId = assetId
                        doneUs = us
                        doneFrame = -1
                    }
                }
                try {
                    codec?.release()
                } catch (_: Exception) {
                }
                extractor?.release()
                codecSurface.release()
                codecSurfaceTexture.release()
                EGL14.eglMakeCurrent(display, EGL14.EGL_NO_SURFACE, EGL14.EGL_NO_SURFACE, EGL14.EGL_NO_CONTEXT)
                EGL14.eglDestroySurface(display, onePixel)
                if (window != EGL14.EGL_NO_SURFACE) EGL14.eglDestroySurface(display, window)
                EGL14.eglDestroyContext(display, context)
                EGL14.eglReleaseThread()
                surfaces[lane].release()
                surfaceTextures[lane].release()
            }
        }

    // The time the target falls at in the file is in microseconds, rounded up: a frame's time in an mp4 is itself
    // rounded to the microsecond, and a tick of the timeline is far longer, so rounding up never reaches a later frame.
    actual fun decodeFrame(assetId: String, localFrame: Long, sampleRate: Int) {
        val us = (localFrame * 1_000_000L + sampleRate - 1) / sampleRate
        lock.lock()
        try {
            // The lane this target goes to: of the lanes that have the file, the one whose picture is the least way
            // before the target, so it decodes forward the least; the lane already showing when neither has it.
            var lane = showLane
            var least = Long.MAX_VALUE
            for (candidate in 0 until 2) {
                if (laneAssetIds[candidate] == assetId) {
                    val picture = texture.pictures.get(candidate)
                    val ahead = if (picture != null && picture.assetId == assetId && picture.timeUs <= us) us - picture.timeUs else Long.MAX_VALUE - 1
                    if (ahead < least || (ahead == least && candidate == showLane)) {
                        lane = candidate
                        least = ahead
                    }
                }
            }
            showLane = lane
            lanePrepared[lane] = false
            laneAssetIds[lane] = assetId
            laneUs[lane] = us
            // A lane that already holds the very picture asked for comes to the front at once, on the caller's own
            // thread: that is a cut onto a clip made ready ahead.
            val held = texture.pictures.get(lane)
            if (held != null && held.assetId == assetId && us >= held.timeUs && us < held.nextTimeUs) texture.front = lane
            changed.signalAll()
        } finally {
            lock.unlock()
        }
    }

    // The clip goes to the lane that is not showing, which opens it and puts that picture on its own Surface while
    // the showing lane carries on. A later prepareClip takes the lane over; a clip never reached just stays behind.
    actual fun prepareClip(assetId: String, localFrame: Long, sampleRate: Int) {
        lock.lock()
        try {
            lanePrepared[1 - showLane] = true
            laneAssetIds[1 - showLane] = assetId
            laneUs[1 - showLane] = (localFrame * 1_000_000L + sampleRate - 1) / sampleRate
            changed.signalAll()
        } finally {
            lock.unlock()
        }
    }

    actual fun getCurrentTexture(): Any? = if (texture.pictures.get(texture.front) == null) null else texture

    actual fun release() {
        lock.lock()
        try {
            released = true
            changed.signalAll()
        } finally {
            lock.unlock()
        }
        for (lane in decoding) lane.join()
        arrivals.quitSafely()
    }
}
