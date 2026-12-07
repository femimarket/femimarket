#ifndef AUDIO_DECODE_H
#define AUDIO_DECODE_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define AUDIO_DECODE_CHANNELS 2

// A whole sound file (wav, mp3 or flac) decoded for audio_engine_add_clip: 48,000 Hz, stereo, interleaved floats,
// the format the engine's device plays. The samples are malloc'd and the caller frees them with audio_decode_free;
// *frame_count is how many stereo frames there are. Null when the file cannot be read as one of the three.
float* audio_decode_file(const char* path, int64_t* frame_count);
void audio_decode_free(float* samples);

#ifdef __cplusplus
}
#endif

#endif // AUDIO_DECODE_H
