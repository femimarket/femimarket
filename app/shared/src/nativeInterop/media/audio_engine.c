#include "audio_engine.h"
#include <stdlib.h>
#include <string.h>
#include <stdatomic.h>
#include <time.h>
#ifdef _WIN32
#include <windows.h>
#endif

#define MINIAUDIO_IMPLEMENTATION
#include "miniaudio.h"

// IND PRAC (Power-of-Two Ring Buffer Sizing): Power-of-two capacities allow index wrapping
// via fast bitwise AND (`idx & CMD_QUEUE_MASK`) instead of expensive integer modulo (`%`).
#define MAX_AUDIO_CLIPS    256
#define CMD_QUEUE_CAPACITY 256
#define CMD_QUEUE_MASK     (CMD_QUEUE_CAPACITY - 1)
#define PREFERRED_PERIOD_FRAMES 480

typedef enum {
    CMD_ADD_CLIP = 1,
    CMD_MOVE_CLIP = 2,
    CMD_REMOVE_CLIP = 3
} CommandType;

typedef struct {
    CommandType type;
    int32_t handle;
    int64_t frame_value; // start_frame for ADD/MOVE
    int64_t frame_count; // sample frame length for ADD
    float* samples;      // heap buffer owned by C engine
} EngineCommand;

typedef struct {
    int32_t handle;
    int64_t start_frame;
    int64_t frame_count;
    float* samples;
} AudioClipSlot;

struct AudioEngineContext {
    ma_device device;
    bool device_initialized;

    // IND PRAC (Lock-Free Atomic State): C11 atomics synchronize transport state and the
    // master frame counter between the high-priority hardware audio thread and the UI thread
    // without OS mutexes or priority inversion.
    atomic_int_fast64_t current_frame;
    atomic_int_fast64_t last_callback_ns;
    atomic_int_fast64_t period_frames;
    atomic_int_fast64_t pending_seek;
    atomic_bool is_playing;

    // Owned exclusively by the real-time audio thread once initialized—zero locking needed.
    AudioClipSlot clips[MAX_AUDIO_CLIPS];
    int32_t clip_count;

    // IND PRAC (Lock-Free SPSC Command Queue): Single-Producer (UI thread) Single-Consumer
    // (Audio thread) ring buffer. Lets the UI add, move, or delete clips while audio is
    // actively playing without blocking the real-time audio callback.
    EngineCommand cmd_queue[CMD_QUEUE_CAPACITY];
    atomic_uint_fast32_t cmd_write_idx;
    atomic_uint_fast32_t cmd_read_idx;

    // IND PRAC (Deferred Memory Reclamation): Never call `free()` or `malloc()` on a
    // real-time audio thread—heap allocators take internal locks and can trigger OS page
    // faults, causing audible clicks. Retired pointers are pushed back to the UI thread
    // via a second lock-free SPSC queue to be freed safely off-thread.
    float* free_queue[CMD_QUEUE_CAPACITY];
    atomic_uint_fast32_t free_write_idx;
    atomic_uint_fast32_t free_read_idx;
};

static inline int64_t get_monotonic_time_ns(void) {
#ifdef _WIN32
    static LARGE_INTEGER freq = {0};
    if (freq.QuadPart == 0) QueryPerformanceFrequency(&freq);
    LARGE_INTEGER counter;
    QueryPerformanceCounter(&counter);
    return (int64_t)((counter.QuadPart * 1000000000LL) / freq.QuadPart);
#else
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (int64_t)ts.tv_sec * 1000000000LL + (int64_t)ts.tv_nsec;
#endif
}

// Runs on UI thread: safely frees PCM buffers retired by the audio thread.
static void drain_retired_buffers(AudioEngineContext* ctx) {
    uint32_t r = atomic_load_explicit(&ctx->free_read_idx, memory_order_relaxed);
    uint32_t w = atomic_load_explicit(&ctx->free_write_idx, memory_order_acquire);

    while (r != w) {
        free(ctx->free_queue[r & CMD_QUEUE_MASK]);
        r++;
    }
    atomic_store_explicit(&ctx->free_read_idx, r, memory_order_release);
}

// Runs ONLY on real-time audio thread: hands a dead buffer pointer back to UI thread.
static void retire_buffer_from_audio_thread(AudioEngineContext* ctx, float* samples) {
    if (!samples) return;
    uint32_t w = atomic_load_explicit(&ctx->free_write_idx, memory_order_relaxed);
    uint32_t r = atomic_load_explicit(&ctx->free_read_idx, memory_order_acquire);
    if ((w - r) < CMD_QUEUE_CAPACITY) {
        ctx->free_queue[w & CMD_QUEUE_MASK] = samples;
        atomic_store_explicit(&ctx->free_write_idx, w + 1, memory_order_release);
    }
}

// Runs ONLY on real-time audio thread: drains pending UI edits in bounded O(N) time.
static void process_commands_on_audio_thread(AudioEngineContext* ctx) {
    uint32_t r = atomic_load_explicit(&ctx->cmd_read_idx, memory_order_relaxed);
    uint32_t w = atomic_load_explicit(&ctx->cmd_write_idx, memory_order_acquire);

    while (r != w) {
        EngineCommand cmd = ctx->cmd_queue[r & CMD_QUEUE_MASK];

        if (cmd.type == CMD_ADD_CLIP) {
            if (ctx->clip_count < MAX_AUDIO_CLIPS) {
                AudioClipSlot* slot = &ctx->clips[ctx->clip_count++];
                slot->handle = cmd.handle;
                slot->start_frame = cmd.frame_value;
                slot->frame_count = cmd.frame_count;
                slot->samples = cmd.samples;
            } else {
                retire_buffer_from_audio_thread(ctx, cmd.samples);
            }
        } else if (cmd.type == CMD_MOVE_CLIP) {
            for (int32_t i = 0; i < ctx->clip_count; i++) {
                if (ctx->clips[i].handle == cmd.handle) {
                    ctx->clips[i].start_frame = cmd.frame_value;
                    break;
                }
            }
        } else if (cmd.type == CMD_REMOVE_CLIP) {
            for (int32_t i = 0; i < ctx->clip_count; i++) {
                if (ctx->clips[i].handle == cmd.handle) {
                    retire_buffer_from_audio_thread(ctx, ctx->clips[i].samples);
                    // IND PRAC (O(1) Swap-Remove): Overwrite removed slot with the last
                    // element instead of shifting array memory on the audio thread.
                    ctx->clips[i] = ctx->clips[ctx->clip_count - 1];
                    ctx->clip_count--;
                    break;
                }
            }
        }
        r++;
    }

    atomic_store_explicit(&ctx->cmd_read_idx, r, memory_order_release);
}

// ============================================================================
// REAL-TIME HARDWARE AUDIO CALLBACK
// ============================================================================
// IND PRAC (Strict Real-Time Audio Safety): Inside this callback, NEVER take a lock,
// allocate/free memory, perform file/network I/O, or log to console. Every single
// operation must execute in deterministic, bounded CPU time.
static void on_audio_callback(ma_device* device, void* output, const void* input, ma_uint32 frame_count) {
    (void)input;
    AudioEngineContext* ctx = (AudioEngineContext*)device->pUserData;
    float* out = (float*)output;
    const int64_t total_samples = (int64_t)frame_count * AUDIO_CHANNELS;

    // 1. Apply pending UI timeline edits lock-free
    process_commands_on_audio_thread(ctx);

    // 2. Apply pending seek atomically at the exact buffer boundary
    int64_t seek_target = atomic_exchange_explicit(&ctx->pending_seek, -1, memory_order_acq_rel);
    int64_t at_frame = (seek_target >= 0)
        ? seek_target
        : atomic_load_explicit(&ctx->current_frame, memory_order_relaxed);

    if (seek_target >= 0) {
        atomic_store_explicit(&ctx->current_frame, at_frame, memory_order_release);
    }

    // 3. Always zero output buffer first (prevents residual noise/screeching when paused)
    memset(out, 0, (size_t)total_samples * sizeof(float));

    if (!atomic_load_explicit(&ctx->is_playing, memory_order_acquire)) {
        atomic_store_explicit(&ctx->last_callback_ns, 0, memory_order_release);
        return;
    }

    const int64_t window_end = at_frame + (int64_t)frame_count;

    // 4. Mix all clips intersecting [at_frame, window_end)
    for (int32_t i = 0; i < ctx->clip_count; i++) {
        const AudioClipSlot* clip = &ctx->clips[i];
        const int64_t clip_start = clip->start_frame;
        const int64_t clip_end = clip_start + clip->frame_count;

        if (clip_start >= window_end || clip_end <= at_frame) {
            continue;
        }

        const int64_t overlap_start = (at_frame > clip_start) ? at_frame : clip_start;
        const int64_t overlap_end = (window_end < clip_end) ? window_end : clip_end;
        const int64_t samples_to_mix = (overlap_end - overlap_start) * AUDIO_CHANNELS;

        const float* src = clip->samples + ((overlap_start - clip_start) * AUDIO_CHANNELS);
        float* dst = out + ((overlap_start - at_frame) * AUDIO_CHANNELS);

        // Tight inner loop auto-vectorizes to NEON (ARM) / AVX (x86) SIMD instructions
        for (int64_t s = 0; s < samples_to_mix; s++) {
            dst[s] += src[s];
        }
    }

    // 5. Hard-clamp master output to [-1.0, 1.0] to prevent DAC integer wrap distortion
    for (int64_t s = 0; s < total_samples; s++) {
        float v = out[s];
        if (v > 1.0f) v = 1.0f;
        else if (v < -1.0f) v = -1.0f;
        out[s] = v;
    }

    // 6. Advance master clock with release semantics so UI/Video threads see updated frame
    int64_t now_ns = get_monotonic_time_ns();
    atomic_store_explicit(&ctx->last_callback_ns, 0, memory_order_relaxed);
    atomic_store_explicit(&ctx->current_frame, window_end, memory_order_relaxed);
    atomic_store_explicit(&ctx->period_frames, (int64_t)frame_count, memory_order_relaxed);
    atomic_store_explicit(&ctx->last_callback_ns, now_ns, memory_order_release);
}

static bool push_command(AudioEngineContext* ctx, EngineCommand cmd) {
    drain_retired_buffers(ctx);

    uint32_t w = atomic_load_explicit(&ctx->cmd_write_idx, memory_order_relaxed);
    uint32_t r = atomic_load_explicit(&ctx->cmd_read_idx, memory_order_acquire);

    if ((w - r) >= CMD_QUEUE_CAPACITY) {
        return false; // Ring buffer full
    }

    ctx->cmd_queue[w & CMD_QUEUE_MASK] = cmd;
    atomic_store_explicit(&ctx->cmd_write_idx, w + 1, memory_order_release);
    return true;
}

AudioEngineContext* audio_engine_create(void) {
    AudioEngineContext* ctx = (AudioEngineContext*)calloc(1, sizeof(AudioEngineContext));
    if (!ctx) return NULL;

    atomic_init(&ctx->current_frame, 0);
    atomic_init(&ctx->last_callback_ns, 0);
    atomic_init(&ctx->period_frames, 0);
    atomic_init(&ctx->pending_seek, -1);
    atomic_init(&ctx->is_playing, false);
    atomic_init(&ctx->cmd_write_idx, 0);
    atomic_init(&ctx->cmd_read_idx, 0);
    atomic_init(&ctx->free_write_idx, 0);
    atomic_init(&ctx->free_read_idx, 0);

    ma_device_config config = ma_device_config_init(ma_device_type_playback);
    config.playback.format   = ma_format_f32;
    config.playback.channels = AUDIO_CHANNELS;
    config.sampleRate        = AUDIO_SAMPLE_RATE;
    config.periodSizeInFrames = PREFERRED_PERIOD_FRAMES;
    config.dataCallback      = on_audio_callback;
    config.pUserData         = ctx;

    if (ma_device_init(NULL, &config, &ctx->device) != MA_SUCCESS) {
        free(ctx);
        return NULL;
    }

    ctx->device_initialized = true;

    // IND PRAC (Warm Hardware Device): Start the OS audio stream immediately and output
    // silence until play() is toggled. Starting/stopping hardware audio devices on every
    // play/pause press adds 50–150 ms of OS driver latency and audible relay pops.
    ma_device_start(&ctx->device);
    return ctx;
}

void audio_engine_destroy(AudioEngineContext* ctx) {
    if (!ctx) return;

    if (ctx->device_initialized) {
        // Blocks until the real-time audio thread exits cleanly—safe to free memory after
        ma_device_uninit(&ctx->device);
    }

    drain_retired_buffers(ctx);

    for (int32_t i = 0; i < ctx->clip_count; i++) {
        free(ctx->clips[i].samples);
    }

    uint32_t r = atomic_load_explicit(&ctx->cmd_read_idx, memory_order_relaxed);
    uint32_t w = atomic_load_explicit(&ctx->cmd_write_idx, memory_order_relaxed);
    while (r != w) {
        EngineCommand cmd = ctx->cmd_queue[r & CMD_QUEUE_MASK];
        if (cmd.type == CMD_ADD_CLIP) {
            free(cmd.samples);
        }
        r++;
    }

    free(ctx);
}

void audio_engine_play(AudioEngineContext* ctx) {
    if (!ctx) return;
    atomic_store_explicit(&ctx->is_playing, true, memory_order_release);
}

void audio_engine_pause(AudioEngineContext* ctx) {
    if (!ctx) return;
    atomic_store_explicit(&ctx->is_playing, false, memory_order_release);
    atomic_store_explicit(&ctx->last_callback_ns, 0, memory_order_release);
}

void audio_engine_seek(AudioEngineContext* ctx, int64_t target_frame) {
    if (!ctx) return;
    int64_t clamped = (target_frame < 0) ? 0 : target_frame;
    atomic_store_explicit(&ctx->pending_seek, clamped, memory_order_release);
    atomic_store_explicit(&ctx->last_callback_ns, 0, memory_order_release);

    // Update immediately if paused so UI scrubbing reflects the new frame right away
    if (!atomic_load_explicit(&ctx->is_playing, memory_order_acquire)) {
        atomic_store_explicit(&ctx->current_frame, clamped, memory_order_release);
    }
}

int64_t audio_engine_get_current_frame(const AudioEngineContext* ctx) {
    if (!ctx) return 0;
    if (!atomic_load_explicit(&ctx->is_playing, memory_order_acquire)) {
        return atomic_load_explicit(&ctx->current_frame, memory_order_acquire);
    }

    int64_t t1, frame, period, t2;
    do {
        t1 = atomic_load_explicit(&ctx->last_callback_ns, memory_order_acquire);
        frame = atomic_load_explicit(&ctx->current_frame, memory_order_relaxed);
        period = atomic_load_explicit(&ctx->period_frames, memory_order_relaxed);
        t2 = atomic_load_explicit(&ctx->last_callback_ns, memory_order_acquire);
    } while (t1 != t2);

    if (t1 == 0 || !atomic_load_explicit(&ctx->is_playing, memory_order_acquire)) {
        return frame;
    }

    int64_t elapsed_ns = get_monotonic_time_ns() - t1;
    if (elapsed_ns < 0) elapsed_ns = 0;
    if (elapsed_ns > 1000000000LL) elapsed_ns = 1000000000LL;

    int64_t elapsed_frames = (elapsed_ns * AUDIO_SAMPLE_RATE) / 1000000000LL;
    if (period > 0 && elapsed_frames > period) {
        elapsed_frames = period;
    }
    // The count runs from the START of the buffer the callback just handed over, not its end: `frame` is the
    // buffer's end, so the start is frame - period. Counting from the end put the picture one buffer ahead of the
    // sound. (The one correction to the pasted diff, which returned frame + elapsed_frames.)
    return frame - period + elapsed_frames;
}

bool audio_engine_is_playing(const AudioEngineContext* ctx) {
    if (!ctx) return false;
    return atomic_load_explicit(&ctx->is_playing, memory_order_acquire);
}

bool audio_engine_add_clip(
    AudioEngineContext* ctx,
    int32_t handle,
    int64_t start_frame,
    const float* samples,
    int64_t frame_count
) {
    if (!ctx || !samples || frame_count <= 0) return false;

    // IND PRAC (Native Heap Ownership): Copy PCM samples onto the C heap on the UI thread
    // so the JVM/Kotlin GC can never move, compact, or collect memory while C is mixing it.
    size_t byte_size = (size_t)frame_count * AUDIO_CHANNELS * sizeof(float);
    float* owned_copy = (float*)malloc(byte_size);
    if (!owned_copy) return false;

    memcpy(owned_copy, samples, byte_size);

    EngineCommand cmd = {
        .type = CMD_ADD_CLIP,
        .handle = handle,
        .frame_value = start_frame,
        .frame_count = frame_count,
        .samples = owned_copy
    };

    if (!push_command(ctx, cmd)) {
        free(owned_copy);
        return false;
    }
    return true;
}

void audio_engine_move_clip(AudioEngineContext* ctx, int32_t handle, int64_t new_start_frame) {
    if (!ctx) return;
    EngineCommand cmd = {
        .type = CMD_MOVE_CLIP,
        .handle = handle,
        .frame_value = new_start_frame,
        .frame_count = 0,
        .samples = NULL
    };
    push_command(ctx, cmd);
}

void audio_engine_remove_clip(AudioEngineContext* ctx, int32_t handle) {
    if (!ctx) return;
    EngineCommand cmd = {
        .type = CMD_REMOVE_CLIP,
        .handle = handle,
        .frame_value = 0,
        .frame_count = 0,
        .samples = NULL
    };
    push_command(ctx, cmd);
}
