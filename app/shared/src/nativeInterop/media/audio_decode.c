#include "audio_decode.h"
#include "audio_engine.h"
#include <stdlib.h>

// miniaudio's own decoder, the same library that plays the sound: it reads wav, mp3 and flac and resamples to the
// rate and channels asked for. Its code is compiled once, in audio_engine.c; this file only uses it.
#include "miniaudio.h"

float* audio_decode_file(const char* path, int64_t* frame_count) {
    if (path == NULL || frame_count == NULL) return NULL;
    ma_decoder_config config = ma_decoder_config_init(ma_format_f32, AUDIO_CHANNELS, AUDIO_SAMPLE_RATE);
    ma_decoder decoder;
    if (ma_decoder_init_file(path, &config, &decoder) != MA_SUCCESS) return NULL;

    // An mp3 may not say how long it is, so the samples are read a second at a time into room that doubles.
    int64_t room = AUDIO_SAMPLE_RATE * 32;
    int64_t frames = 0;
    float* samples = (float*)malloc((size_t)room * AUDIO_CHANNELS * sizeof(float));
    while (samples != NULL) {
        if (frames + AUDIO_SAMPLE_RATE > room) {
            room *= 2;
            float* grown = (float*)realloc(samples, (size_t)room * AUDIO_CHANNELS * sizeof(float));
            if (grown == NULL) {
                free(samples);
                samples = NULL;
                break;
            }
            samples = grown;
        }
        ma_uint64 read = 0;
        ma_result result = ma_decoder_read_pcm_frames(&decoder, samples + frames * AUDIO_CHANNELS, AUDIO_SAMPLE_RATE, &read);
        frames += (int64_t)read;
        if (result != MA_SUCCESS || read == 0) break;
    }
    ma_decoder_uninit(&decoder);
    if (samples == NULL) return NULL;
    *frame_count = frames;
    return samples;
}

void audio_decode_free(float* samples) {
    free(samples);
}
