// The JNI side of NativeVideoDecoder and mediaAudioDecode on the JVM (desktop), next to audio_engine_jni.c, which is
// NativeAudioEngine's. Each function only passes the call through to video_decoder.h or audio_decode.h.
#include <jni.h>
#include <stdint.h>
#include "video_decoder.h"
#include "audio_decode.h"

JNIEXPORT jlong JNICALL
Java_market_femi_ui_NativeVideoDecoder_nativeCreate(JNIEnv* env, jobject thiz) {
    (void)env;
    (void)thiz;
    return (jlong)(intptr_t)video_decoder_create();
}

JNIEXPORT void JNICALL
Java_market_femi_ui_NativeVideoDecoder_nativeDestroy(JNIEnv* env, jobject thiz, jlong ptr) {
    (void)env;
    (void)thiz;
    video_decoder_destroy((VideoDecoder*)(intptr_t)ptr);
}

JNIEXPORT void JNICALL
Java_market_femi_ui_NativeVideoDecoder_nativeRequest(
    JNIEnv* env,
    jobject thiz,
    jlong ptr,
    jstring path,
    jlong localFrame,
    jint sampleRate
) {
    (void)thiz;
    const char* path_text = (*env)->GetStringUTFChars(env, path, NULL);
    if (!path_text) return;
    video_decoder_request((VideoDecoder*)(intptr_t)ptr, path_text, (int64_t)localFrame, (int32_t)sampleRate);
    (*env)->ReleaseStringUTFChars(env, path, path_text);
}

JNIEXPORT void JNICALL
Java_market_femi_ui_NativeVideoDecoder_nativePrepare(
    JNIEnv* env,
    jobject thiz,
    jlong ptr,
    jstring path,
    jlong localFrame,
    jint sampleRate
) {
    (void)thiz;
    const char* path_text = (*env)->GetStringUTFChars(env, path, NULL);
    if (!path_text) return;
    video_decoder_prepare((VideoDecoder*)(intptr_t)ptr, path_text, (int64_t)localFrame, (int32_t)sampleRate);
    (*env)->ReleaseStringUTFChars(env, path, path_text);
}

// The newest finished picture's serial, with its width and height written into `size`; -1 before any picture exists.
JNIEXPORT jlong JNICALL
Java_market_femi_ui_NativeVideoDecoder_nativeCurrent(JNIEnv* env, jobject thiz, jlong ptr, jintArray size) {
    (void)thiz;
    int32_t width = 0;
    int32_t height = 0;
    int64_t serial = -1;
    if (!video_decoder_current((VideoDecoder*)(intptr_t)ptr, &width, &height, &serial, NULL, NULL, 0)) return -1;
    jint width_height[2] = {(jint)width, (jint)height};
    (*env)->SetIntArrayRegion(env, size, 0, 2, width_height);
    return (jlong)serial;
}

// The picture copied as BGRA straight into the memory at `address`: a Skia bitmap's own pixels, outside the JVM's
// heap, so no frame ever becomes a Kotlin array.
JNIEXPORT jlong JNICALL
Java_market_femi_ui_NativeVideoDecoder_nativeCopyCurrent(
    JNIEnv* env,
    jobject thiz,
    jlong ptr,
    jlong address,
    jint rowBytes,
    jint width,
    jint height
) {
    (void)env;
    (void)thiz;
    return (jlong)video_decoder_copy_current((VideoDecoder*)(intptr_t)ptr, (uint8_t*)(intptr_t)address, (int32_t)rowBytes, (int32_t)width, (int32_t)height);
}

// mediaAudioDecode is a top-level Kotlin function in UiMediaAudio.jvm.kt, whose class is UiMediaAudio_jvmKt; JNI
// writes the underscore in a class name as _1.
JNIEXPORT jfloatArray JNICALL
Java_market_femi_ui_UiMediaAudio_1jvmKt_nativeAudioDecode(JNIEnv* env, jclass clazz, jstring path) {
    (void)clazz;
    const char* path_text = (*env)->GetStringUTFChars(env, path, NULL);
    if (!path_text) return NULL;
    int64_t frame_count = 0;
    float* samples = audio_decode_file(path_text, &frame_count);
    (*env)->ReleaseStringUTFChars(env, path, path_text);
    if (!samples) return NULL;
    jfloatArray decoded = (*env)->NewFloatArray(env, (jsize)(frame_count * AUDIO_DECODE_CHANNELS));
    if (decoded) (*env)->SetFloatArrayRegion(env, decoded, 0, (jsize)(frame_count * AUDIO_DECODE_CHANNELS), samples);
    audio_decode_free(samples);
    return decoded;
}
