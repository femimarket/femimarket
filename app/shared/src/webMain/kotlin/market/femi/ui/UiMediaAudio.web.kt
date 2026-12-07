@file:OptIn(ExperimentalWasmJsInterop::class)

package market.femi.ui

import kotlin.js.ExperimentalWasmJsInterop
import kotlin.js.Promise
import org.khronos.webgl.Float32Array
import org.khronos.webgl.toFloatArray

// The file as UiFiles.web.kt keeps it (the browser's own storage), decoded by the browser's own decodeAudioData.
// A context made at 48,000 Hz gives the sound back at 48,000 Hz whatever rate the file has. Sound that is not
// stereo is rendered once into two channels, which mixes it by Web Audio's own up and down mixing rules (one
// channel becomes both, 5.1 is folded down). Then left and right are woven into one array, frame by frame.
@JsFun("""(name) => navigator.storage.getDirectory()
    .then((directory) => directory.getFileHandle(name))
    .then((handle) => handle.getFile())
    .then((file) => file.arrayBuffer())
    .then((bytes) => new OfflineAudioContext(2, 1, 48000).decodeAudioData(bytes))
    .then((decoded) => {
        if (decoded.numberOfChannels === 2) return decoded;
        const mix = new OfflineAudioContext(2, decoded.length, 48000);
        const source = mix.createBufferSource();
        source.buffer = decoded;
        source.connect(mix.destination);
        source.start();
        return mix.startRendering();
    })
    .then((stereo) => {
        const left = stereo.getChannelData(0);
        const right = stereo.getChannelData(1);
        const samples = new Float32Array(stereo.length * 2);
        for (let frame = 0; frame < stereo.length; frame++) {
            samples[frame * 2] = left[frame];
            samples[frame * 2 + 1] = right[frame];
        }
        return samples;
    })""")
private external fun mediaAudioDecodeFile(name: String): Promise<Float32Array>

actual suspend fun mediaAudioDecode(name: String): FloatArray = mediaAudioDecodeFile(name).await().toFloatArray()
