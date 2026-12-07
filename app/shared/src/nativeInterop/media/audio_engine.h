#ifndef AUDIO_ENGINE_H
#define AUDIO_ENGINE_H

#include <stdint.h>
#include <stdbool.h>

#ifdef __cplusplus
extern "C" {
#endif

#define AUDIO_SAMPLE_RATE 48000
#define AUDIO_CHANNELS    2

// IND PRAC (Opaque Pointer / PImpl Pattern): Exposing only a forward-declared struct
// keeps miniaudio.h completely hidden from JNI and Kotlin/Native cinterop. This speeds
// up compilation and guarantees binary ABI stability across engine updates.
typedef struct AudioEngineContext AudioEngineContext;

// Lifecycle
AudioEngineContext* audio_engine_create(void);
void audio_engine_destroy(AudioEngineContext* ctx);

// Transport & Master Clock
// IND PRAC (Fixed-Width Types): Always use int32_t and int64_t instead of C `int` or
// `long` (whose byte sizes vary across Windows/Linux/ARM) so types map 1:1 to Kotlin Int/Long.
void audio_engine_play(AudioEngineContext* ctx);
void audio_engine_pause(AudioEngineContext* ctx);
void audio_engine_seek(AudioEngineContext* ctx, int64_t target_frame);
int64_t audio_engine_get_current_frame(const AudioEngineContext* ctx);
bool audio_engine_is_playing(const AudioEngineContext* ctx);

// Clip Mutations (Called from UI thread; applied lock-free on real-time audio thread)
bool audio_engine_add_clip(
    AudioEngineContext* ctx,
    int32_t handle,
    int64_t start_frame,
    const float* samples,
    int64_t frame_count
);
void audio_engine_move_clip(AudioEngineContext* ctx, int32_t handle, int64_t new_start_frame);
void audio_engine_remove_clip(AudioEngineContext* ctx, int32_t handle);

#ifdef __cplusplus
}
#endif

#endif // AUDIO_ENGINE_H
