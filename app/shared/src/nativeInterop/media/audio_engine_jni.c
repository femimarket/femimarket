#include <jni.h>
#include <stdint.h>
#include "audio_engine.h"

JNIEXPORT jlong JNICALL
Java_market_femi_ui_NativeAudioEngine_nativeCreate(JNIEnv* env, jobject thiz) {
    (void)env;
    (void)thiz;
    return (jlong)(intptr_t)audio_engine_create();
}

JNIEXPORT void JNICALL
Java_market_femi_ui_NativeAudioEngine_nativeDestroy(JNIEnv* env, jobject thiz, jlong ptr) {
    (void)env;
    (void)thiz;
    AudioEngineContext* ctx = (AudioEngineContext*)(intptr_t)ptr;
    audio_engine_destroy(ctx);
}

JNIEXPORT jboolean JNICALL
Java_market_femi_ui_NativeAudioEngine_nativeAddClip(
    JNIEnv* env,
    jobject thiz,
    jlong ptr,
    jint handle,
    jlong startFrame,
    jfloatArray samples,
    jlong frameCount
) {
    (void)thiz;
    AudioEngineContext* ctx = (AudioEngineContext*)(intptr_t)ptr;
    if (!ctx || !samples) return JNI_FALSE;

    // Pin/copy JVM float array on the UI thread; JNI_ABORT skips copying back read-only data
    jfloat* raw = (*env)->GetFloatArrayElements(env, samples, NULL);
    if (!raw) return JNI_FALSE;

    bool ok = audio_engine_add_clip(
        ctx,
        (int32_t)handle,
        (int64_t)startFrame,
        raw,
        (int64_t)frameCount
    );

    (*env)->ReleaseFloatArrayElements(env, samples, raw, JNI_ABORT);
    return ok ? JNI_TRUE : JNI_FALSE;
}

JNIEXPORT void JNICALL
Java_market_femi_ui_NativeAudioEngine_nativeMoveClip(
    JNIEnv* env,
    jobject thiz,
    jlong ptr,
    jint handle,
    jlong newStartFrame
) {
    (void)env;
    (void)thiz;
    AudioEngineContext* ctx = (AudioEngineContext*)(intptr_t)ptr;
    audio_engine_move_clip(ctx, (int32_t)handle, (int64_t)newStartFrame);
}

JNIEXPORT void JNICALL
Java_market_femi_ui_NativeAudioEngine_nativeRemoveClip(
    JNIEnv* env,
    jobject thiz,
    jlong ptr,
    jint handle
) {
    (void)env;
    (void)thiz;
    AudioEngineContext* ctx = (AudioEngineContext*)(intptr_t)ptr;
    audio_engine_remove_clip(ctx, (int32_t)handle);
}

JNIEXPORT void JNICALL
Java_market_femi_ui_NativeAudioEngine_nativePlay(JNIEnv* env, jobject thiz, jlong ptr) {
    (void)env;
    (void)thiz;
    audio_engine_play((AudioEngineContext*)(intptr_t)ptr);
}

JNIEXPORT void JNICALL
Java_market_femi_ui_NativeAudioEngine_nativePause(JNIEnv* env, jobject thiz, jlong ptr) {
    (void)env;
    (void)thiz;
    audio_engine_pause((AudioEngineContext*)(intptr_t)ptr);
}

JNIEXPORT void JNICALL
Java_market_femi_ui_NativeAudioEngine_nativeSeekFrame(
    JNIEnv* env,
    jobject thiz,
    jlong ptr,
    jlong targetFrame
) {
    (void)env;
    (void)thiz;
    audio_engine_seek((AudioEngineContext*)(intptr_t)ptr, (int64_t)targetFrame);
}

JNIEXPORT jlong JNICALL
Java_market_femi_ui_NativeAudioEngine_nativeCurrentFrame(JNIEnv* env, jobject thiz, jlong ptr) {
    (void)env;
    (void)thiz;
    return (jlong)audio_engine_get_current_frame((AudioEngineContext*)(intptr_t)ptr);
}

JNIEXPORT jboolean JNICALL
Java_market_femi_ui_NativeAudioEngine_nativeIsPlaying(JNIEnv* env, jobject thiz, jlong ptr) {
    (void)env;
    (void)thiz;
    return audio_engine_is_playing((AudioEngineContext*)(intptr_t)ptr) ? JNI_TRUE : JNI_FALSE;
}
