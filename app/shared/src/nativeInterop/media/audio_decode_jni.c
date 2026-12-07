#include <jni.h>
#include <stdint.h>
#include "audio_engine.h"
#include "miniaudio.h"

// The Android half of mediaAudioDecode (UiMediaAudio.android.kt): the sound file at `path` decoded whole by
// miniaudio's own decoder (wav, mp3, flac) into the engine's format, AUDIO_SAMPLE_RATE Hz, AUDIO_CHANNELS channels,
// 32-bit float, interleaved. NULL when the file cannot be opened, is none of those three, or is longer than a Java
// array can hold. miniaudio's implementation is compiled once, in audio_engine.c; here the header only declares it.
JNIEXPORT jfloatArray JNICALL
Java_market_femi_ui_UiMediaAudio_1androidKt_mediaAudioDecodeNative(JNIEnv* env, jclass clazz, jstring path) {
    (void)clazz;
    const char* file = (*env)->GetStringUTFChars(env, path, NULL);
    if (!file) return NULL;

    ma_decoder_config config = ma_decoder_config_init(ma_format_f32, AUDIO_CHANNELS, AUDIO_SAMPLE_RATE);
    ma_uint64 frame_count = 0;
    void* frames = NULL;
    ma_result result = ma_decode_file(file, &config, &frame_count, &frames);
    (*env)->ReleaseStringUTFChars(env, path, file);
    if (result != MA_SUCCESS) return NULL;

    if (frame_count * AUDIO_CHANNELS > INT32_MAX) {
        ma_free(frames, NULL);
        return NULL;
    }
    jfloatArray samples = (*env)->NewFloatArray(env, (jsize)(frame_count * AUDIO_CHANNELS));
    if (samples) {
        (*env)->SetFloatArrayRegion(env, samples, 0, (jsize)(frame_count * AUDIO_CHANNELS), (const jfloat*)frames);
    }
    ma_free(frames, NULL);
    return samples;
}
