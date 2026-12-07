@file:OptIn(ExperimentalWasmJsInterop::class)

package market.femi.ui

import kotlin.js.ExperimentalWasmJsInterop
import org.khronos.webgl.Float32Array
import org.khronos.webgl.toFloat32Array
import org.w3c.dom.HTMLCanvasElement

// The sound engine on the web. The browser's audio thread runs media.audio.worklet.js, which does what
// audio_engine.c's callback does; this side only writes what it wants into memory both threads share
// (a SharedArrayBuffer, read and written with Atomics) and sends the clips over. The page must be cross-origin
// isolated for that memory to exist, and making the engine says so plainly when it is not. The numbers 0..3 below are the places the worklet's own comment names:
// ints[0] playing, ints[1] the seek's sequence, ints[2] the last seek taken, ints[3] the count's sequence,
// doubles[0] the seek's frame, doubles[1] the count.
//
// The context is made at 48,000 Hz, the timeline's rate, so the browser does any resampling for the sound card. It
// starts suspended until the user has touched the page (the browsers' autoplay rule), so play resumes it; from then
// on it stays running and paused sound is silence, as audio_engine.c keeps its device warm. Edits made before the
// worklet's file has loaded wait in `waiting` and are sent in order once it has.
@JsFun("""() => {
    if (!crossOriginIsolated) throw new Error("the sound engine needs shared memory, which a page has only when its server sends the isolation headers (COOP and COEP, or Document-Isolation-Policy)");
    const state = new SharedArrayBuffer(32);
    const context = new AudioContext({ sampleRate: 48000, latencyHint: "interactive" });
    const engine = { context, ints: new Int32Array(state, 0, 4), doubles: new Float64Array(state, 16, 2), port: null, waiting: [], seek: 0 };
    context.audioWorklet.addModule("/media.audio.worklet.js").then(() => {
        const node = new AudioWorkletNode(context, "media-audio-engine", { numberOfInputs: 0, outputChannelCount: [2], processorOptions: { state } });
        node.connect(context.destination);
        for (const edit of engine.waiting) node.port.postMessage(edit);
        engine.waiting = null;
        engine.port = node.port;
    });
    return engine;
}""")
private external fun mediaAudioCreate(): JsAny

// The samples are copied once into shared memory, which the worklet then reads in place for as long as the clip
// lives. False when the browser has no memory for them, as audio_engine_add_clip answers a failed malloc.
@JsFun("""(engine, handle, start, samples, length) => {
    let shared;
    try { shared = new Float32Array(new SharedArrayBuffer(length * 8)); } catch (error) { return false; }
    shared.set(samples.subarray(0, length * 2));
    const edit = { add: handle, start, length, samples: shared };
    if (engine.port === null) engine.waiting.push(edit); else engine.port.postMessage(edit);
    return true;
}""")
private external fun mediaAudioAddClip(engine: JsAny, handle: Int, start: Double, samples: Float32Array, length: Double): Boolean

@JsFun("""(engine, handle, start) => {
    const edit = { move: handle, start };
    if (engine.port === null) engine.waiting.push(edit); else engine.port.postMessage(edit);
}""")
private external fun mediaAudioMoveClip(engine: JsAny, handle: Int, start: Double)

@JsFun("""(engine, handle) => {
    const edit = { remove: handle };
    if (engine.port === null) engine.waiting.push(edit); else engine.port.postMessage(edit);
}""")
private external fun mediaAudioRemoveClip(engine: JsAny, handle: Int)

@JsFun("""(engine) => {
    Atomics.store(engine.ints, 0, 1);
    engine.context.resume();
}""")
private external fun mediaAudioPlay(engine: JsAny)

@JsFun("(engine) => { Atomics.store(engine.ints, 0, 0); }")
private external fun mediaAudioPause(engine: JsAny)

// The frame is written between two steps of the seek's sequence (odd while it is being written), so the worklet
// never takes a frame half written. The worklet takes it at its next block of sound.
@JsFun("""(engine, target) => {
    engine.seek = target;
    Atomics.add(engine.ints, 1, 1);
    engine.doubles[0] = target;
    Atomics.add(engine.ints, 1, 1);
}""")
private external fun mediaAudioSeek(engine: JsAny, target: Double)

// A seek the worklet has not taken yet is the count already, so a scrub shows at once, also while the context is
// still suspended. Otherwise the count is read where the worklet writes it, again if it changed while being read.
@JsFun("""(engine) => {
    if (Atomics.load(engine.ints, 1) !== Atomics.load(engine.ints, 2)) return engine.seek;
    for (;;) {
        const seq = Atomics.load(engine.ints, 3);
        if (seq & 1) continue;
        const count = engine.doubles[1];
        if (Atomics.load(engine.ints, 3) === seq) return count;
    }
}""")
private external fun mediaAudioCurrentFrame(engine: JsAny): Double

@JsFun("(engine) => Atomics.load(engine.ints, 0) === 1")
private external fun mediaAudioIsPlaying(engine: JsAny): Boolean

@JsFun("(engine) => { engine.context.close(); }")
private external fun mediaAudioRelease(engine: JsAny)

actual class NativeAudioEngine actual constructor() {
    private val engine = mediaAudioCreate()

    actual fun addClip(handle: Int, startFrame: Long, samples: FloatArray, frameCount: Long): Boolean =
        mediaAudioAddClip(engine, handle, startFrame.toDouble(), samples.toFloat32Array(), frameCount.toDouble())

    actual fun moveClip(handle: Int, newStartFrame: Long) = mediaAudioMoveClip(engine, handle, newStartFrame.toDouble())

    actual fun removeClip(handle: Int) = mediaAudioRemoveClip(engine, handle)

    actual fun play() = mediaAudioPlay(engine)

    actual fun pause() = mediaAudioPause(engine)

    // A frame before the start is the start, as audio_engine_seek clamps it.
    actual fun seekFrame(targetFrame: Long) = mediaAudioSeek(engine, maxOf(0L, targetFrame).toDouble())

    actual fun currentFrame(): Long = mediaAudioCurrentFrame(engine).toLong()

    actual fun isPlaying(): Boolean = mediaAudioIsPlaying(engine)

    actual fun release() = mediaAudioRelease(engine)
}

// The mp4 decoder on the web. media.video.worker.js decodes in a worker of its own and draws onto this canvas, whose
// drawing side is handed to it once, here. The page never waits for the worker: it writes the picture it wants into
// shared memory, and the newest thing written is the only one that counts. The numbers below are the places the
// worker's own comment names: ints[0] the target's sequence, ints[2] a wake-up on its way, ints[3] pictures drawn,
// doubles[0] the file's slot, doubles[1] the place in ticks, doubles[2] ticks per second.
//
// The canvas fills whatever box it is put in and keeps the picture's shape inside it (object-fit: contain) on
// black. It takes no pointer events: it is a picture, and the Compose surface under it keeps the gestures.
@JsFun("""() => {
    if (!crossOriginIsolated) throw new Error("the video decoder needs shared memory, which a page has only when its server sends the isolation headers (COOP and COEP, or Document-Isolation-Policy)");
    const state = new SharedArrayBuffer(56);
    const canvas = document.createElement("canvas");
    const worker = new Worker("/media.video.worker.js", { type: "module" });
    const offscreen = canvas.transferControlToOffscreen();
    worker.postMessage({ state, canvas: offscreen }, [offscreen]);
    return { canvas, worker, ints: new Int32Array(state, 0, 4), doubles: new Float64Array(state, 16, 5), slots: new Map(), slot: -1, frame: -1, rate: -1 };
}""")
private external fun mediaVideoCreate(): JsAny

// A file is named to the worker once and from then on is a number, its slot. The same target as last time is
// nothing new, so a paused timeline costs nothing. One wake-up message is enough however many targets are written
// before the worker reads: it only ever reads the newest.
@JsFun("""(decoder, assetId, frame, rate) => {
    let slot = decoder.slots.get(assetId);
    if (slot === undefined) {
        slot = decoder.slots.size;
        decoder.slots.set(assetId, slot);
        decoder.worker.postMessage({ open: slot, name: assetId });
    }
    if (slot === decoder.slot && frame === decoder.frame && rate === decoder.rate) return;
    decoder.slot = slot;
    decoder.frame = frame;
    decoder.rate = rate;
    Atomics.add(decoder.ints, 0, 1);
    decoder.doubles[0] = slot;
    decoder.doubles[1] = frame;
    decoder.doubles[2] = rate;
    Atomics.add(decoder.ints, 0, 1);
    if (Atomics.compareExchange(decoder.ints, 2, 0, 1) === 0) decoder.worker.postMessage(0);
}""")
private external fun mediaVideoDecode(decoder: JsAny, assetId: String, frame: Double, rate: Int)

// A clip that is coming up is named to the worker by a message, since it happens once per clip and must not be
// lost the way an older target may be. The worker gets it ready on a second decoder while the clip being shown
// plays on, so the picture is already there when its first target arrives. The file the page is asking for now
// goes along: it is the clip the cut leads out of, so the worker knows a jump away from it ends the making ready.
@JsFun("""(decoder, assetId, frame, rate) => {
    let slot = decoder.slots.get(assetId);
    if (slot === undefined) {
        slot = decoder.slots.size;
        decoder.slots.set(assetId, slot);
        decoder.worker.postMessage({ open: slot, name: assetId });
    }
    decoder.worker.postMessage({ prepare: slot, frame, rate, from: decoder.slot });
}""")
private external fun mediaVideoPrepare(decoder: JsAny, assetId: String, frame: Double, rate: Int)

@JsFun("(decoder) => Atomics.load(decoder.ints, 3) > 0 ? decoder.canvas : null")
private external fun mediaVideoTexture(decoder: JsAny): HTMLCanvasElement?

// Ending the worker closes the files it held open.
@JsFun("""(decoder) => {
    decoder.worker.terminate();
    decoder.canvas.remove();
}""")
private external fun mediaVideoRelease(decoder: JsAny)

actual class NativeVideoDecoder actual constructor() {
    private val decoder = mediaVideoCreate()

    actual fun prepareClip(assetId: String, localFrame: Long, sampleRate: Int) =
        mediaVideoPrepare(decoder, assetId, localFrame.toDouble(), sampleRate)

    actual fun decodeFrame(assetId: String, localFrame: Long, sampleRate: Int) =
        mediaVideoDecode(decoder, assetId, localFrame.toDouble(), sampleRate)

    // The canvas once the worker has drawn a first picture on it; the canvas keeps the last picture until the next
    // is ready, so the handle is the same object from then on.
    actual fun getCurrentTexture(): Any? = mediaVideoTexture(decoder)

    actual fun release() = mediaVideoRelease(decoder)
}
