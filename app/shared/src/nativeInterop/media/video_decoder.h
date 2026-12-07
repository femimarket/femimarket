#ifndef VIDEO_DECODER_H
#define VIDEO_DECODER_H

#include <stdint.h>
#include <stdbool.h>

#ifdef __cplusplus
extern "C" {
#endif

// The mp4 decoder behind NativeVideoDecoder: it is asked for "the picture of this file at this time" and keeps the
// newest finished picture ready for the screen. This header is the whole contract. video_decoder_apple.m is its body
// on macOS and iOS (VideoToolbox); another platform's body implements these same six functions.
typedef struct VideoDecoder VideoDecoder;

VideoDecoder* video_decoder_create(void);
void video_decoder_destroy(VideoDecoder* decoder);

// Asks for the picture of the mp4 at `path` at local_frame / sample_rate seconds: the last frame whose time is at or
// before that. It never waits for a decode: it writes the request down and wakes the decode thread. Only the newest
// request counts, and one ahead of what is already decoded in the same file carries on from there.
void video_decoder_request(VideoDecoder* decoder, const char* path, int64_t local_frame, int32_t sample_rate);

// Makes the mp4 at `path` ready ahead of a cut. The file is opened and the picture at local_frame / sample_rate
// seconds and the few after it are decoded and held aside, on that file's own decoder, while the clip on screen
// carries on untouched. When video_decoder_request then asks for this file, its picture is the current one in that
// same call. One clip is held ready at a time: a newer call takes its place, and a request for a file that is
// neither the one on screen nor this one lets it go. It never waits.
void video_decoder_prepare(VideoDecoder* decoder, const char* path, int64_t local_frame, int32_t sample_rate);

// The newest finished picture: its size in pixels, a serial that goes up by one with each new picture, its time in
// its own file in seconds, and its file's path (copied into `path`, at most path_size bytes). The picture asked for
// last is given as soon as it is decoded; until then the one before stays. False before any picture exists.
bool video_decoder_current(VideoDecoder* decoder, int32_t* width, int32_t* height, int64_t* serial, double* seconds, char* path, int32_t path_size);

// Copies the newest finished picture into `pixels` as BGRA, row_bytes per row, for a screen that draws from memory.
// width and height are the ones video_decoder_current gave. Its serial, or -1 when there is no picture or it is not
// that size.
int64_t video_decoder_copy_current(VideoDecoder* decoder, uint8_t* pixels, int32_t row_bytes, int32_t width, int32_t height);

#ifdef __cplusplus
}
#endif

#endif // VIDEO_DECODER_H
