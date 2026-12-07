// The sound engine on the web: what audio_engine.c's hardware callback does, run on the browser's audio thread
// (an AudioWorklet), 128 frames at a time at 48,000 Hz. UiMediaEngine.web.kt starts it and shares `state` with it.
//
// `state` is one SharedArrayBuffer both threads read and write with no lock:
//   ints[PLAYING]      1 while playing, written by the page
//   ints[SEEK_SEQ]     odd while the page is writing a seek, then even again: a new even number is a new seek
//   ints[APPLIED_SEQ]  the last seek this thread has taken, written here
//   ints[CLOCK_SEQ]    odd while this thread is writing the count, then even again
//   doubles[SEEK]      the frame to jump to
//   doubles[CLOCK]     the count: the timeline frame the next block of sound starts at
// A count is a whole number in a double, exact up to 2^53 frames. The odd/even numbers around each double are how a
// reader knows it did not read a value half written (a seqlock), since Atomics cannot read a double.
const PLAYING = 0;
const SEEK_SEQ = 1;
const APPLIED_SEQ = 2;
const CLOCK_SEQ = 3;
const SEEK = 0;
const CLOCK = 1;

// The clips sit in arrays made once, as audio_engine.c's fixed slots do, so nothing is allocated while sound runs.
const MAX_AUDIO_CLIPS = 256;

class MediaAudioEngine extends AudioWorkletProcessor {
    constructor(options) {
        super();
        this.ints = new Int32Array(options.processorOptions.state, 0, 4);
        this.doubles = new Float64Array(options.processorOptions.state, 16, 2);
        this.applied = 0;
        this.count = 0;
        this.handles = new Int32Array(MAX_AUDIO_CLIPS);
        this.starts = new Float64Array(MAX_AUDIO_CLIPS);
        this.lengths = new Float64Array(MAX_AUDIO_CLIPS);
        this.samples = new Array(MAX_AUDIO_CLIPS).fill(null);
        this.clips = 0;
        // The page's edits arrive here between two blocks of sound, never during one, so a clip is whole or absent.
        this.port.onmessage = (event) => {
            const edit = event.data;
            if (edit.add !== undefined && this.clips < MAX_AUDIO_CLIPS) {
                this.handles[this.clips] = edit.add;
                this.starts[this.clips] = edit.start;
                this.lengths[this.clips] = edit.length;
                this.samples[this.clips] = edit.samples;
                this.clips++;
            }
            if (edit.move !== undefined) {
                for (let clip = 0; clip < this.clips; clip++) {
                    if (this.handles[clip] === edit.move) {
                        this.starts[clip] = edit.start;
                        break;
                    }
                }
            }
            if (edit.remove !== undefined) {
                for (let clip = 0; clip < this.clips; clip++) {
                    if (this.handles[clip] === edit.remove) {
                        // The last clip takes the removed one's place, so nothing is shifted.
                        this.clips--;
                        this.handles[clip] = this.handles[this.clips];
                        this.starts[clip] = this.starts[this.clips];
                        this.lengths[clip] = this.lengths[this.clips];
                        this.samples[clip] = this.samples[this.clips];
                        this.samples[this.clips] = null;
                        break;
                    }
                }
            }
        };
    }

    process(inputs, outputs) {
        const left = outputs[0][0];
        const right = outputs[0][1];

        // A seek the page asked for is taken at the start of a block, playing or not. A seek still being written
        // (odd) or changed while it was read waits for the next block, 2.7 ms later.
        const seekSeq = Atomics.load(this.ints, SEEK_SEQ);
        if (seekSeq !== this.applied && (seekSeq & 1) === 0) {
            const target = this.doubles[SEEK];
            if (Atomics.load(this.ints, SEEK_SEQ) === seekSeq) {
                this.count = target;
                this.applied = seekSeq;
                Atomics.add(this.ints, CLOCK_SEQ, 1);
                this.doubles[CLOCK] = this.count;
                Atomics.add(this.ints, CLOCK_SEQ, 1);
                // The count is published before the seek is marked taken, so the page never reads the old count as
                // the answer to its seek.
                Atomics.store(this.ints, APPLIED_SEQ, seekSeq);
            }
        }

        // The browser hands over the block already silent. Paused, it stays silent and the count stands still.
        if (Atomics.load(this.ints, PLAYING) === 0) return true;

        // Every clip that overlaps this block is added into it.
        const end = this.count + left.length;
        for (let clip = 0; clip < this.clips; clip++) {
            const clipStart = this.starts[clip];
            const clipEnd = clipStart + this.lengths[clip];
            if (clipStart >= end || clipEnd <= this.count) continue;
            const from = this.count > clipStart ? this.count : clipStart;
            const to = end < clipEnd ? end : clipEnd;
            const samples = this.samples[clip];
            let source = (from - clipStart) * 2;
            for (let frame = from - this.count; frame < to - this.count; frame++) {
                left[frame] += samples[source];
                right[frame] += samples[source + 1];
                source += 2;
            }
        }

        // Held inside -1..1, as audio_engine.c clamps before the sound card.
        for (let frame = 0; frame < left.length; frame++) {
            if (left[frame] > 1) left[frame] = 1;
            else if (left[frame] < -1) left[frame] = -1;
            if (right[frame] > 1) right[frame] = 1;
            else if (right[frame] < -1) right[frame] = -1;
        }

        this.count = end;
        Atomics.add(this.ints, CLOCK_SEQ, 1);
        this.doubles[CLOCK] = this.count;
        Atomics.add(this.ints, CLOCK_SEQ, 1);
        return true;
    }
}

registerProcessor("media-audio-engine", MediaAudioEngine);
