#ifndef VIDEO_DECODER_APPLE_H
#define VIDEO_DECODER_APPLE_H

#include <CoreVideo/CoreVideo.h>
#include "video_decoder.h"

// Apple only: the newest finished picture itself, as the decoder made it, for a layer that shows it with no copy.
// The caller owns one reference and releases it. Null before any picture exists.
CVPixelBufferRef video_decoder_retain_current(VideoDecoder* decoder, int64_t* serial);

#endif // VIDEO_DECODER_APPLE_H
