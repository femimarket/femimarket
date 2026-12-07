package market.femi.ui

import kotlin.concurrent.Volatile

// IND PRAC (Integer Tick Timebase): Pro audio/video engines (AVFoundation, Media3, DAWs)
// never store timeline positions as Float/Double seconds because floating-point rounding
// drifts over long timelines. 48,000 Hz is the hardware native rate on iOS/Android/Desktop
// and divides cleanly into standard video frame rates (24, 25, 30, 60, 120 fps).
const val SAMPLE_RATE = 48_000
const val CHANNELS = 2

// ============================================================================
// 1. NATIVE C BRIDGE CONTRACT
// ============================================================================

// IND PRAC (Primitive ABI Boundary): Keep cross-language boundaries strictly to raw
// primitives (Int -> int32_t, Long -> int64_t, FloatArray -> float*). Avoid Kotlin
// objects, generics, or value classes across JNI/cinterop to prevent heap boxing,
// GC pressure, and bytecode name mangling.
expect class NativeAudioEngine() {
    fun addClip(handle: Int, startFrame: Long, samples: FloatArray, frameCount: Long): Boolean
    fun moveClip(handle: Int, newStartFrame: Long)
    fun removeClip(handle: Int)
    fun play()
    fun pause()
    fun seekFrame(targetFrame: Long)
    fun currentFrame(): Long
    fun isPlaying(): Boolean
    fun release()
}

// IND PRAC (Zero-Copy GPU Video Pipeline): Never decode video frames into Kotlin ByteArrays.
// Uncompressed 4K RGBA is ~33 MB per frame and triggers immediate GC stalls. Platform
// decoders (MediaCodec, VideoToolbox, WebCodecs) decode directly into a hardware GPU
// texture and pass only an opaque handle back to the UI layer.
expect class NativeVideoDecoder() {
    fun prepareClip(assetId: String, localFrame: Long, sampleRate: Int)
    fun decodeFrame(assetId: String, localFrame: Long, sampleRate: Int)
    fun getCurrentTexture(): Any?
    fun release()
}

// ============================================================================
// 2. SINGLE TIMELINE (Single Source of Truth)
// ============================================================================

// IND PRAC (Single Unified Timeline): UI must talk to ONE timeline model with unified
// handles. Splitting into separate AudioTimeline and VideoTimeline classes forces the UI
// to duplicate drag/trim/delete state and reconcile edits across two sources of truth.
class Timeline(private val nativeAudio: NativeAudioEngine) {

    // IND PRAC (Immutable Copy-on-Write Snapshots + Structure of Arrays):
    // Packing metadata into flat primitive arrays (SoA) maximizes CPU cache locality.
    // Swapping an @Volatile snapshot reference on edits lets render/UI loops read without
    // mutex locks and without ConcurrentModificationException.
    private class AudioSnapshot(
        val handles: IntArray,
        val startFrames: LongArray,
        val durationFrames: LongArray
    )

    private class VideoSnapshot(
        val handles: IntArray,
        val assetIds: Array<String>,
        val startFrames: LongArray,
        val durationFrames: LongArray
    )

    private var nextHandle = 1
    private var lastPreparedVideoHandle = -1

    @Volatile
    private var audioSnap = AudioSnapshot(IntArray(0), LongArray(0), LongArray(0))

    @Volatile
    private var videoSnap = VideoSnapshot(IntArray(0), emptyArray(), LongArray(0), LongArray(0))

    val audioHandles: IntArray get() = audioSnap.handles
    val videoHandles: IntArray get() = videoSnap.handles

    // --- Add Clips ---
    fun addAudioClip(startMs: Long, samples: FloatArray): Int {
        return addAudioClipAtFrame((startMs * SAMPLE_RATE) / 1_000L, samples)
    }

    fun addAudioClipAtFrame(startFrame: Long, samples: FloatArray): Int {
        val handle = nextHandle++
        val frameCount = (samples.size / CHANNELS).toLong()

        // Push PCM ownership down to C immediately so Kotlin does not retain audio buffers
        // in hot DSP loops.
        if (!nativeAudio.addClip(handle, startFrame, samples, frameCount)) {
            return -1
        }

        val old = audioSnap
        val size = old.handles.size
        audioSnap = AudioSnapshot(
            handles = old.handles.copyOf(size + 1).apply { this[size] = handle },
            startFrames = old.startFrames.copyOf(size + 1).apply { this[size] = startFrame },
            durationFrames = old.durationFrames.copyOf(size + 1).apply { this[size] = frameCount }
        )
        return handle
    }

    fun addVideoClip(assetId: String, startMs: Long, durationMs: Long): Int {
        return addVideoClipAtFrame(
            assetId = assetId,
            startFrame = (startMs * SAMPLE_RATE) / 1_000L,
            durationFrames = (durationMs * SAMPLE_RATE) / 1_000L
        )
    }

    fun addVideoClipAtFrame(assetId: String, startFrame: Long, durationFrames: Long): Int {
        val handle = nextHandle++
        val old = videoSnap
        val size = old.handles.size

        videoSnap = VideoSnapshot(
            handles = old.handles.copyOf(size + 1).apply { this[size] = handle },
            assetIds = Array(size + 1) { i -> if (i < size) old.assetIds[i] else assetId },
            startFrames = old.startFrames.copyOf(size + 1).apply { this[size] = startFrame },
            durationFrames = old.durationFrames.copyOf(size + 1).apply { this[size] = durationFrames }
        )
        lastPreparedVideoHandle = -1
        return handle
    }

    // --- Unified UI Edits ---
    // IND PRAC (Handle-Based Polymorphic Dispatch): UI passes a single Int handle for
    // any track item. Timeline routes the mutation internally without UI branching.
    fun moveClip(handle: Int, newStartMs: Long) {
        moveClipToFrame(handle, (newStartMs * SAMPLE_RATE) / 1_000L)
    }

    fun moveClipToFrame(handle: Int, newStartFrame: Long) {
        val aOld = audioSnap
        val aIdx = indexOf(aOld.handles, handle)
        if (aIdx >= 0) {
            val newStarts = aOld.startFrames.copyOf()
            newStarts[aIdx] = newStartFrame
            audioSnap = AudioSnapshot(aOld.handles, newStarts, aOld.durationFrames)
            nativeAudio.moveClip(handle, newStartFrame)
            return
        }

        val vOld = videoSnap
        val vIdx = indexOf(vOld.handles, handle)
        if (vIdx >= 0) {
            val newStarts = vOld.startFrames.copyOf()
            newStarts[vIdx] = newStartFrame
            videoSnap = VideoSnapshot(vOld.handles, vOld.assetIds, newStarts, vOld.durationFrames)
            lastPreparedVideoHandle = -1
        }
    }

    fun removeClip(handle: Int) {
        val aOld = audioSnap
        val aIdx = indexOf(aOld.handles, handle)
        if (aIdx >= 0) {
            val newSize = aOld.handles.size - 1
            val newHandles = IntArray(newSize)
            val newStarts = LongArray(newSize)
            val newDurations = LongArray(newSize)
            var dst = 0
            for (src in aOld.handles.indices) {
                if (src == aIdx) continue
                newHandles[dst] = aOld.handles[src]
                newStarts[dst] = aOld.startFrames[src]
                newDurations[dst] = aOld.durationFrames[src]
                dst++
            }
            audioSnap = AudioSnapshot(newHandles, newStarts, newDurations)
            nativeAudio.removeClip(handle)
            return
        }

        val vOld = videoSnap
        val vIdx = indexOf(vOld.handles, handle)
        if (vIdx >= 0) {
            val newSize = vOld.handles.size - 1
            val newHandles = IntArray(newSize)
            val newAssets = Array(newSize) { "" }
            val newStarts = LongArray(newSize)
            val newDurations = LongArray(newSize)
            var dst = 0
            for (src in vOld.handles.indices) {
                if (src == vIdx) continue
                newHandles[dst] = vOld.handles[src]
                newAssets[dst] = vOld.assetIds[src]
                newStarts[dst] = vOld.startFrames[src]
                newDurations[dst] = vOld.durationFrames[src]
                dst++
            }
            videoSnap = VideoSnapshot(newHandles, newAssets, newStarts, newDurations)
            lastPreparedVideoHandle = -1
        }
    }

    // --- Video Sync Lookup ---
    fun syncVideoAt(timelineFrame: Long, decoder: NativeVideoDecoder): Boolean {
        val snap = videoSnap
        for (i in snap.handles.indices) {
            val start = snap.startFrames[i]
            val end = start + snap.durationFrames[i]
            if (timelineFrame in start until end) {
                decoder.decodeFrame(snap.assetIds[i], timelineFrame - start, SAMPLE_RATE)
                return true
            }
        }
        return false
    }

    fun prepareUpcomingVideoAt(timelineFrame: Long, lookaheadFrames: Long, decoder: NativeVideoDecoder) {
        val snap = videoSnap
        val horizon = timelineFrame + lookaheadFrames
        var nearestIdx = -1
        var nearestStart = Long.MAX_VALUE

        for (i in snap.handles.indices) {
            val start = snap.startFrames[i]
            if (start > timelineFrame && start <= horizon && start < nearestStart) {
                nearestStart = start
                nearestIdx = i
            }
        }

        if (nearestIdx >= 0) {
            val handle = snap.handles[nearestIdx]
            if (handle != lastPreparedVideoHandle) {
                decoder.prepareClip(snap.assetIds[nearestIdx], 0L, SAMPLE_RATE)
                lastPreparedVideoHandle = handle
            }
        }
    }

    fun resetVideoPrefetch() {
        lastPreparedVideoHandle = -1
    }

    private fun indexOf(handles: IntArray, target: Int): Int {
        for (i in handles.indices) {
            if (handles[i] == target) return i
        }
        return -1
    }
}

// ============================================================================
// 3. AUDIO ENGINE (Master Clock Facade)
// ============================================================================

// IND PRAC (Audio Master Clock): Human hearing detects a 1–2 ms audio gap immediately,
// whereas eyes tolerate 16–33 ms video frame drops. Therefore, the hardware audio DAC
// sample counter in C is the single master clock; UI playheads and video decoders slave to it.
class AudioEngine(private val nativeAudio: NativeAudioEngine) {

    val currentFrame: Long
        get() = nativeAudio.currentFrame()

    val currentMs: Long
        get() = (currentFrame * 1_000L) / SAMPLE_RATE

    val isPlaying: Boolean
        get() = nativeAudio.isPlaying()

    fun play() = nativeAudio.play()
    fun pause() = nativeAudio.pause()
    fun seekFrame(frame: Long) = nativeAudio.seekFrame(frame.coerceAtLeast(0L))
    fun seekMs(ms: Long) = seekFrame((ms.coerceAtLeast(0L) * SAMPLE_RATE) / 1_000L)
    fun release() = nativeAudio.release()
}

// ============================================================================
// 4. VIDEO ENGINE (Slaved to AudioEngine.currentFrame)
// ============================================================================

// IND PRAC (VSync-Driven Video Slave): Video never runs its own timer/clock. On each
// display VSync (Choreographer on Android, CADisplayLink on iOS), the UI calls
// onScreenRefresh(), which samples AudioEngine.currentFrame and presents the matching frame.
class VideoEngine(
    private val timeline: Timeline,
    private val audioEngine: AudioEngine
) {
    private val decoder = NativeVideoDecoder()

    fun onScreenRefresh(): Any? {
        val nowFrame = audioEngine.currentFrame
        val hasFrame = timeline.syncVideoAt(nowFrame, decoder)
        timeline.prepareUpcomingVideoAt(nowFrame, SAMPLE_RATE / 2L, decoder) // 500 ms pre-roll
        if (!hasFrame) return null
        return decoder.getCurrentTexture()
    }

    fun onScrubFrame(draggedFrame: Long): Any? {
        audioEngine.pause()
        audioEngine.seekFrame(draggedFrame)
        timeline.resetVideoPrefetch()
        if (!timeline.syncVideoAt(draggedFrame, decoder)) return null
        return decoder.getCurrentTexture()
    }

    fun release() {
        decoder.release()
    }
}
