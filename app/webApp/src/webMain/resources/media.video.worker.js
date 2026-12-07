// The mp4 decoder on the web: NativeVideoDecoder's body, in a worker of its own so decoding never holds up the page.
// It reads the file from the browser's own storage (OPFS) through a sync access handle, which only a worker gets,
// takes the file apart with mediabunny, decodes with the browser's own decoder (WebCodecs) and draws the picture
// onto the page's canvas, whose drawing side was handed to this worker. UiMediaEngine.web.kt starts it.
//
// It does what video_decoder_apple.m does, with the same three numbers:
// IND PRAC (seek = nearest keyframe before, then decode forward): a frame of H.264 is only readable after the frames
// it is built on, so a time is reached by starting at the keyframe before it. Two things keep that from being paid
// twice: a request ahead of the last decoded frame carries on from there, and the last few decoded pictures are
// kept, so a small step back is already in memory and is drawn with no decoding.
// IND PRAC (decode ahead): a few frames past the one on screen are decoded, so the next is ready when it is due.
// IND PRAC (pre-roll at a cut): the clip named by prepareClip is decoded ahead of its cut by a second decoder.
//
// IND PRAC (kept pictures are ImageBitmaps): a browser's decoder lends out only a handful of VideoFrames and stops
// when they are all held, so a decoded frame is copied into an ImageBitmap, the browser's own kept picture for
// drawing on a canvas again and again, and the VideoFrame is given straight back.
//
// The page never waits on this worker. It writes the picture it wants into `state`, a SharedArrayBuffer, and the
// newest thing written is the only one that counts. This worker writes back what is on the canvas.
//   ints[TARGET_SEQ]        odd while the page is writing a target, then even again; 0 until the first one
//   ints[SHOWN_SEQ]         odd while this worker is writing what it drew, then even again
//   ints[WAKING]            1 while a wake-up message from the page is on its way
//   ints[PICTURES]          how many pictures have been drawn; 0 means the canvas is still empty
//   doubles[TARGET_SLOT]    which file, by the number the page gave it when it named it
//   doubles[TARGET_FRAME]   the place in that file, in ticks
//   doubles[TARGET_RATE]    ticks per second
//   doubles[SHOWN_SLOT]     the file of the picture on the canvas
//   doubles[SHOWN_SECONDS]  that picture's own time in its file
// The odd/even numbers around the doubles are how a reader knows it did not read values half written (a seqlock).
import { ALL_FORMATS, EncodedPacketSink, Input, StreamSource } from "./mediabunny.min.mjs";

const TARGET_SEQ = 0;
const SHOWN_SEQ = 1;
const WAKING = 2;
const PICTURES = 3;
const TARGET_SLOT = 0;
const TARGET_FRAME = 1;
const TARGET_RATE = 2;
const SHOWN_SLOT = 3;
const SHOWN_SECONDS = 4;

// Decoded pictures kept: enough for the frames H.264 hands back out of order, a short step back, and the ones ahead.
const KEPT_PICTURES = 16;
// Frames decoded past the one asked for.
const DECODED_AHEAD = 6;
// On the way from a keyframe to a far frame, only this many frames before it are kept as pictures.
const KEPT_BEFORE_TARGET = 7;
// Pictures held for the clip made ready ahead of a cut: its first one and the ones decoded ahead of it.
const READY_PICTURES = DECODED_AHEAD + 1;
// Packets handed to a decoder and not yet started: enough that it never runs dry on the way to a far frame, few
// enough that a new target throws little away.
const PACKETS_QUEUED = 8;

let ints = null;
let doubles = null;
let canvas = null;
let context = null;

// The files the page has named, by slot. Once opened a file stays open, so coming back to it is fast. An opened
// file knows every frame by its place in decode order:
//   meta       each frame's time and whether decoding can start at it, with no bytes
//   shown      shown[k] is the decode index of the k-th frame in the order they are shown
//   place      place[d] is where frame d comes in the order they are shown
//   index      from a decoded picture's time stamp back to its decode index
const assets = [];

// The two decoders and what each holds. One is `showing`: it follows the page's target, keeps KEPT_PICTURES and
// draws. The other is `preparing`: it gets the clip named by prepareClip ready, keeps READY_PICTURES and draws
// nothing. At the cut they change places.
//   decoder    the browser's decoder, made when first needed
//   slot       the file it is set up for, -1 for none
//   run        counts the times it started over, so a picture from before a restart is told apart and dropped
//   start      the keyframe it started at
//   fed        the last frame handed to it, by decode index; -1 for none
//   ended      the file's last frame has been handed over; and the decoder has given out its last picture
//   out        where the last picture it gave out comes in the order they are shown; -1 for none
//   target     the frame it is after, by decode index
//   kept       the pictures held, by decode index
//   making     the frames given out whose pictures are still being copied
//   triedFor   the frame the last restart was for, and how many restarts in a row it has had with no picture of
//              it coming: a frame that decodes and gives no picture is not tried over and over
//   waited     the last frame handed over when a wait began for a wanted picture the decoder is holding back
//   pushed     the last frame handed over when that wait ended with the picture still missing: one more may go in
//   from       for the one preparing: the file the page was asking for when its clip was named
let showing = { decoder: null, slot: -1, run: 0, start: 0, fed: -1, ended: false, flushed: false, out: -1, target: -1, kept: new Map(), making: new Set(), triedFor: -1, tries: 0, waited: -2, pushed: -2, from: -1 };
let preparing = { decoder: null, slot: -1, run: 0, start: 0, fed: -1, ended: false, flushed: false, out: -1, target: -1, kept: new Map(), making: new Set(), triedFor: -1, tries: 0, waited: -2, pushed: -2, from: -1 };

// The clip prepareClip named, where in it play will start, and the file the page was asking for when it was named
// (the clip the cut leads out of); or null.
let prepare = null;

// The picture on the canvas.
let drawnSlot = -1;
let drawnIndex = -1;

let pumping = false;
let again = false;

// One pass does one small thing for each decoder (open a file, start over, draw, hand over one frame) and then
// reads the target again, so a new target is acted on at once. It runs when the page writes a target or names a
// clip to prepare, when a decoder gives a picture and when a decoder has room for more.
async function pump() {
    if (pumping) {
        again = true;
        return;
    }
    pumping = true;
    try {
        for (;;) {
            again = false;
            Atomics.store(ints, WAKING, 0);

            let seq = 0;
            let targetSlot = 0;
            let targetSeconds = 0;
            for (;;) {
                seq = Atomics.load(ints, TARGET_SEQ);
                if (seq & 1) continue;
                targetSlot = doubles[TARGET_SLOT];
                targetSeconds = doubles[TARGET_FRAME] / doubles[TARGET_RATE];
                if (Atomics.load(ints, TARGET_SEQ) === seq) break;
            }

            // Whether this pass did something that can make more to do, so another pass follows it.
            let busy = false;
            for (const line of [showing, preparing]) {
                // What this decoder is after: the page's target for the one showing, the named clip for the other.
                if (line === showing ? seq === 0 : prepare === null) continue;
                const slot = line === showing ? targetSlot : prepare.slot;
                const seconds = line === showing ? targetSeconds : prepare.seconds;
                const asset = assets[slot];
                // A target can be read before the message that names its file; that message is next and runs this
                // again. A file that could not be opened yet is looked at again when its wait is over.
                if (asset === undefined || asset.failed !== undefined || asset.waiting === true) continue;

                if (asset.meta === undefined) {
                    try {
                        const handle = await (await navigator.storage.getDirectory()).getFileHandle(asset.name);
                        // Read-only, so the page can still read the file while it is open here (browsers without
                        // that mode ignore the word and hold the file alone).
                        asset.file = await handle.createSyncAccessHandle({ mode: "read-only" });
                        const input = new Input({
                            formats: ALL_FORMATS,
                            source: new StreamSource({
                                read: (start, end) => {
                                    const bytes = new Uint8Array(end - start);
                                    asset.file.read(bytes, { at: start });
                                    return bytes;
                                },
                                getSize: () => asset.file.getSize(),
                            }),
                        });
                        const track = await input.getPrimaryVideoTrack();
                        if (track === null) throw new Error("the file holds no video");
                        const config = await track.getDecoderConfig();
                        if (config === null) throw new Error("the browser cannot decode this video");
                        // Each picture is given out as soon as it is decoded, not held back in the decoder.
                        asset.config = { ...config, optimizeForLatency: true };
                        asset.width = track.displayWidth;
                        asset.height = track.displayHeight;
                        asset.rotation = track.rotation;
                        asset.sink = new EncodedPacketSink(track);
                        // The file's whole list of frames, read once from its table with none of their bytes.
                        const meta = [];
                        for await (const packet of asset.sink.packets(undefined, undefined, { metadataOnly: true })) meta.push(packet);
                        if (meta.length === 0) throw new Error("the file holds no frames");
                        asset.shown = meta.map((packet, decodeIndex) => decodeIndex).sort((one, other) => meta[one].timestamp - meta[other].timestamp);
                        asset.place = new Array(meta.length);
                        asset.index = new Map();
                        for (let at = 0; at < meta.length; at++) {
                            // `at` counts the order shown for the first line and the decode order for the second.
                            asset.place[asset.shown[at]] = at;
                            asset.index.set(meta[at].microsecondTimestamp, at);
                        }
                        asset.meta = meta;
                    } catch (error) {
                        if (error.name === "NotFoundError" || error.name === "NoModificationAllowedError") {
                            // The file is not there yet, or a download still holds it open for writing: it is tried
                            // again in a quarter of a second, and meanwhile a target in another file is still served.
                            asset.waiting = true;
                            setTimeout(() => {
                                asset.waiting = false;
                                pump();
                            }, 250);
                            continue;
                        }
                        asset.failed = String(error);
                        console.error("media.video.worker: " + asset.name + ": " + asset.failed);
                    }
                    // The target may have moved while the file opened, so it is read again before going on.
                    busy = true;
                    break;
                }

                // The clip on screen needs no making ready.
                if (line === preparing && slot === showing.slot) {
                    prepare = null;
                    continue;
                }

                // The frame shown at that time: the last one, in the order they are shown, whose time is at or
                // before it; the first frame for a time before it. And the keyframe decoding must start from.
                let low = 0;
                let high = asset.shown.length - 1;
                while (low < high) {
                    const middle = (low + high + 1) >> 1;
                    if (asset.meta[asset.shown[middle]].timestamp <= seconds) low = middle;
                    else high = middle - 1;
                }
                const target = asset.shown[low];
                let keyframe = target;
                while (keyframe > 0 && asset.meta[keyframe].type !== "key") keyframe -= 1;

                // Another file than the one this decoder holds; for the one showing, the cut into the clip made
                // ready is that clip's decoder taking over with the pictures it already has.
                const other = line.slot !== slot;
                const taken = other && line === showing && preparing.slot === slot;
                // The same file, and the wanted picture is neither kept, nor being copied, nor still to come out
                // of the decoder where it stands: only starting again at the keyframe reaches it.
                const restart = !other && !line.kept.has(target) && !line.making.has(target)
                    && !(line.start <= keyframe && line.fed >= keyframe - 1 && asset.place[target] > line.out && !line.flushed);
                if (restart && line.triedFor === target && line.tries >= 2) continue;
                if (other || restart) {
                    // A clip made ready for a cut out of some other clip is dropped when the screen jumps away to a
                    // file that is neither; one named while the screen was already asking for this file stays.
                    const dropped = other && !taken && line === showing && (prepare !== null ? prepare.from !== slot : preparing.slot >= 0 && preparing.from !== slot);
                    // The pictures held from where a decoder stood go: on a move to another file they belong to
                    // the clip before, and on a restart the new ones are earlier in time, so keeping the latest
                    // would drop them first.
                    for (const emptied of taken ? [showing] : dropped ? [showing, preparing] : [line]) {
                        emptied.run++;
                        for (const picture of emptied.kept.values()) picture.close();
                        emptied.kept.clear();
                        emptied.making.clear();
                        if (emptied.decoder !== null && emptied.decoder.state !== "closed") emptied.decoder.reset();
                        emptied.slot = -1;
                        emptied.fed = -1;
                        emptied.ended = false;
                        emptied.flushed = false;
                        emptied.out = -1;
                        emptied.waited = -2;
                        emptied.pushed = -2;
                    }
                    if (taken || dropped) prepare = null;
                    if (taken) {
                        showing = preparing;
                        preparing = line;
                        busy = true;
                        break;
                    }
                    if (line.decoder === null || line.decoder.state === "closed") {
                        line.decoder = new VideoDecoder({
                            output: (frame) => {
                                const decodeIndex = line.slot < 0 ? undefined : assets[line.slot].index.get(frame.timestamp);
                                if (decodeIndex === undefined) {
                                    frame.close();
                                    return;
                                }
                                line.out = assets[line.slot].place[decodeIndex];
                                // A frame far before the target was only needed by the decoder, so no picture is
                                // kept of it; for a clip being made ready, that is every frame before the target.
                                if (decodeIndex < line.target - (line === showing ? KEPT_BEFORE_TARGET : 0)) {
                                    frame.close();
                                    pump();
                                    return;
                                }
                                const from = line.run;
                                const places = assets[line.slot].place;
                                line.making.add(decodeIndex);
                                createImageBitmap(frame).then(
                                    (picture) => {
                                        frame.close();
                                        if (from !== line.run) {
                                            picture.close();
                                            return;
                                        }
                                        line.making.delete(decodeIndex);
                                        if (decodeIndex === line.triedFor) line.tries = 0;
                                        if (line.kept.has(decodeIndex)) line.kept.get(decodeIndex).close();
                                        else if (line.kept.size >= (line === showing ? KEPT_PICTURES : READY_PICTURES)) {
                                            // Every place is taken: the picture shown earliest goes. Playing
                                            // moves forward in time, so it is the least likely to be asked for.
                                            let earliest = -1;
                                            for (const held of line.kept.keys()) if (earliest < 0 || places[held] < places[earliest]) earliest = held;
                                            line.kept.get(earliest).close();
                                            line.kept.delete(earliest);
                                        }
                                        line.kept.set(decodeIndex, picture);
                                        pump();
                                    },
                                    () => {
                                        frame.close();
                                        if (from === line.run) line.making.delete(decodeIndex);
                                        pump();
                                    },
                                );
                            },
                            error: (error) => {
                                console.error("media.video.worker: " + String(error));
                                if (line.slot >= 0) assets[line.slot].failed = String(error);
                                line.slot = -1;
                            },
                        });
                        line.decoder.ondequeue = pump;
                    }
                    line.decoder.configure(asset.config);
                    line.slot = slot;
                    line.from = line === preparing ? prepare.from : -1;
                    line.start = keyframe;
                    line.fed = keyframe - 1;
                    line.tries = restart && line.triedFor === target ? line.tries + 1 : 1;
                    line.triedFor = target;
                }
                line.target = target;

                // A picture that is kept is drawn at once, with no decoding. Until the wanted one is here the
                // canvas keeps the picture before, so the pictures on the way to a target never flash by. The
                // decoder that is preparing only keeps its pictures, for the cut.
                if (line === showing && line.kept.has(target) && (drawnSlot !== slot || drawnIndex !== target)) {
                    const picture = line.kept.get(target);
                    if (canvas.width !== asset.width || canvas.height !== asset.height) {
                        canvas.width = asset.width;
                        canvas.height = asset.height;
                    }
                    if (asset.rotation === 0) {
                        context.drawImage(picture, 0, 0, asset.width, asset.height);
                    } else {
                        // A file that says it is turned is drawn turned about the canvas's middle.
                        context.save();
                        context.translate(asset.width / 2, asset.height / 2);
                        context.rotate((asset.rotation * Math.PI) / 180);
                        context.drawImage(picture, -picture.width / 2, -picture.height / 2, picture.width, picture.height);
                        context.restore();
                    }
                    drawnSlot = slot;
                    drawnIndex = target;
                    Atomics.add(ints, SHOWN_SEQ, 1);
                    doubles[SHOWN_SLOT] = slot;
                    doubles[SHOWN_SECONDS] = asset.meta[target].timestamp;
                    Atomics.add(ints, SHOWN_SEQ, 1);
                    Atomics.add(ints, PICTURES, 1);
                }

                // One more frame to the decoder. With the wanted picture here, DECODED_AHEAD more are decoded past
                // it, if decoding stands at or after it. Without it, frames go in up to that same point.
                const ahead = target + DECODED_AHEAD < asset.meta.length - 1 ? target + DECODED_AHEAD : asset.meta.length - 1;
                const here = line.kept.has(target);
                const more = here ? line.fed >= target && line.fed < ahead : line.fed < ahead || line.pushed === line.fed;
                if (!here && !more && !line.ended && !line.making.has(target) && line.waited !== line.fed) {
                    // Everything up to that point went in and the wanted picture has still not come out: a decoder
                    // may hold a frame back until later ones arrive. If it is still missing a little later, one
                    // more frame goes in, and so on, one at a time.
                    const waitedAfter = line.fed;
                    const waitedRun = line.run;
                    line.waited = line.fed;
                    setTimeout(() => {
                        if (waitedRun === line.run && waitedAfter === line.fed && !line.kept.has(line.target) && !line.making.has(line.target)) {
                            line.pushed = line.fed;
                            pump();
                        }
                    }, 60);
                }
                if (more && !line.ended && line.decoder.decodeQueueSize < PACKETS_QUEUED) {
                    const next = line.fed + 1;
                    const packet = next === 0 ? await asset.sink.getFirstPacket() : await asset.sink.getNextPacket(asset.meta[next - 1]);
                    line.decoder.decode(packet.toEncodedVideoChunk());
                    line.fed = next;
                    if (next === asset.meta.length - 1) {
                        // The file's last frame: the decoder is told to give out every picture it still holds.
                        line.ended = true;
                        const flushedRun = line.run;
                        line.decoder.flush().then(
                            () => {
                                if (flushedRun === line.run) {
                                    line.flushed = true;
                                    pump();
                                }
                            },
                            () => {},
                        );
                    }
                    busy = true;
                }
            }

            if (!busy && !again) break;
        }
    } finally {
        pumping = false;
    }
}

onmessage = (event) => {
    const message = event.data;
    if (message.state !== undefined) {
        ints = new Int32Array(message.state, 0, 4);
        doubles = new Float64Array(message.state, 16, 5);
        canvas = message.canvas;
        context = canvas.getContext("2d", { alpha: false });
    }
    if (message.open !== undefined) assets[message.open] = { name: message.name };
    if (message.prepare !== undefined) prepare = { slot: message.prepare, seconds: message.frame / message.rate, from: message.from };
    pump();
};
