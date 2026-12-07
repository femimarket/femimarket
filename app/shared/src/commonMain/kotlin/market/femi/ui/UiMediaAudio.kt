package market.femi.ui

// A sound file decoded whole for Timeline.addAudioClip: 48,000 Hz, stereo, interleaved, each sample -1..1.
// `name` is the file's name in the device's file store (UiFiles.kt), the same store NativeVideoDecoder opens an
// assetId from.
expect suspend fun mediaAudioDecode(name: String): FloatArray
