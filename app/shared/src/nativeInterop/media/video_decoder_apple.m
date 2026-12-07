// The mp4 decoder on macOS and iOS: AVFoundation reads the file's sample table, VideoToolbox decodes on the device's
// hardware decoder, and the pictures stay as the decoder made them (NV12 on an IOSurface) until a screen asks.
//
// IND PRAC (seek = nearest keyframe before, then decode forward): a frame of H.264 is only readable after the frames
// it is built on, so every player and editor (ffmpeg, AVFoundation, ExoPlayer) reaches a time by starting at the
// keyframe before it. Two things keep that from being paid twice: a request ahead of the last decoded frame carries
// on from there, and the last few decoded pictures are kept, so a small step back is already in memory.
// IND PRAC (decode ahead): a player decodes a few frames past the one on screen, so the next one is ready when the
// clock reaches it.
// IND PRAC (pre-roll at a cut): an editor's player opens the next clip and decodes its first frames before the
// playhead reaches the cut, on that clip's own decoder, so the cut shows on the refresh it falls on.

#import <AVFoundation/AVFoundation.h>
#import <VideoToolbox/VideoToolbox.h>
#import <Accelerate/Accelerate.h>
#include <pthread.h>
#include <fcntl.h>
#include <unistd.h>
#include "video_decoder.h"
#include "video_decoder_apple.h"

// Files kept open at once: the clips either side of a cut stay ready, so going back over a cut opens nothing.
#define OPEN_ASSETS 4
// Decoded pictures kept: enough for the frames H.264 hands back out of order, a short step back, and the ones ahead.
#define KEPT_PICTURES 16
// Frames decoded past the one asked for.
#define DECODED_AHEAD 6
// On the way from a keyframe to a far frame, only this many frames before it are handed back as pictures.
#define KEPT_BEFORE_TARGET 7
// Pictures held for the clip made ready ahead of a cut: its first one and the ones decoded ahead of it.
#define READY_PICTURES (DECODED_AHEAD + 1)

typedef struct {
    char path[1024];
    int file;
    CMVideoFormatDescriptionRef format;
    VTDecompressionSessionRef session;
    int32_t timescale;
    int64_t count;
    // Each sample by its place in decode order: when it is shown on the track's own timeline (in timescale units),
    // for how long, where its bytes sit in the file, and whether decoding can start at it.
    int64_t* time;
    int64_t* duration;
    int64_t* offset;
    int32_t* size;
    uint8_t* sync;
    // shown_order[k] is the decode index of the k-th frame in the order they are shown.
    int32_t* shown_order;
    // The last sample handed to this file's decoder since it last started at a keyframe; -1 when none.
    int64_t last_decoded;
    // A frame that was decoded and gave no picture, so it is not tried over and over; -1 when none.
    int64_t gave_no_picture;
    // A number no other opened file has had, sent along with every frame, so a picture that comes back late is
    // known for the file it belongs to.
    uint32_t id;
    uint64_t last_used;
} Asset;

struct VideoDecoder {
    pthread_mutex_t lock;
    pthread_cond_t wake;
    pthread_t thread;
    bool stopping;

    // The newest request, written by video_decoder_request.
    char want_path[1024];
    int64_t want_local_frame;
    int32_t want_sample_rate;
    uint64_t want_serial;

    // The clip to make ready ahead of a cut, written by video_decoder_prepare; an empty path when there is none.
    char ready_path[1024];
    int64_t ready_local_frame;
    int32_t ready_sample_rate;
    // The file the screen was asking for when that clip was named: the clip the cut leads out of.
    char ready_from_path[1024];

    Asset assets[OPEN_ASSETS];
    uint64_t uses;
    uint32_t opened;
    // The asset on screen, which the kept pictures belong to, or null.
    Asset* active;
    int64_t kept_index[KEPT_PICTURES];
    CVPixelBufferRef kept_picture[KEPT_PICTURES];
    // The asset made ready for the cut ahead, which the ready pictures belong to, or null.
    Asset* ready;
    int64_t ready_index[READY_PICTURES];
    CVPixelBufferRef ready_picture[READY_PICTURES];

    // The picture a screen is given.
    CVPixelBufferRef current;
    int64_t current_index;
    int64_t current_serial;
    double current_seconds;
    char current_path[1024];
};

// The decode index of the frame shown at local_frame / sample_rate seconds: the last one, in the order they are
// shown, whose time is at or before it; the first frame for a time before it.
static int64_t wanted_decode_index(const Asset* asset, int64_t local_frame, int32_t sample_rate) {
    int64_t low = 0;
    int64_t high = asset->count - 1;
    while (low < high) {
        int64_t middle = (low + high + 1) / 2;
        if (asset->time[asset->shown_order[middle]] * sample_rate <= local_frame * asset->timescale) low = middle;
        else high = middle - 1;
    }
    return asset->shown_order[low];
}

// Makes the picture asked for last the current one, if it is decoded. Called with the lock held, by each of the
// three functions a screen reads through, so a picture decoded ahead of time shows in the same refresh it is asked for.
static void show_wanted_if_decoded(VideoDecoder* decoder) {
    Asset* asset = decoder->active;
    if (asset == NULL || strcmp(asset->path, decoder->want_path) != 0) return;
    int64_t wanted = wanted_decode_index(asset, decoder->want_local_frame, decoder->want_sample_rate);
    if (decoder->current != NULL && decoder->current_index == wanted && strcmp(decoder->current_path, asset->path) == 0) return;
    for (int32_t kept = 0; kept < KEPT_PICTURES; kept++) {
        if (decoder->kept_picture[kept] != NULL && decoder->kept_index[kept] == wanted) {
            if (decoder->current != NULL) CVPixelBufferRelease(decoder->current);
            decoder->current = CVPixelBufferRetain(decoder->kept_picture[kept]);
            decoder->current_index = wanted;
            decoder->current_serial += 1;
            decoder->current_seconds = (double)asset->time[wanted] / (double)asset->timescale;
            strlcpy(decoder->current_path, asset->path, sizeof(decoder->current_path));
            return;
        }
    }
}

// VideoToolbox hands each decoded picture here, on its own thread, with the file's id and the frame's decode index
// it was sent with. It goes among the kept pictures if its file is the one on screen, among the ready ones if its
// file is the one made ready, and nowhere if the screen has moved on from its file. When every place is taken, the
// picture shown earliest goes: playing moves forward in time, so that is the one least likely to be asked for
// again, and a frame decoded early but shown late (the one B-frames lean on) is never the one dropped.
static void picture_decoded(void* decoder_pointer, void* id_and_index, OSStatus status, VTDecodeInfoFlags flags, CVImageBufferRef picture, CMTime time, CMTime duration) {
    (void)flags;
    (void)time;
    (void)duration;
    if (status != noErr || picture == NULL) return;
    VideoDecoder* decoder = (VideoDecoder*)decoder_pointer;
    uint32_t id = (uint32_t)((uint64_t)(uintptr_t)id_and_index >> 32);
    int64_t decode_index = (int64_t)((uint64_t)(uintptr_t)id_and_index & 0xffffffffu);
    pthread_mutex_lock(&decoder->lock);
    Asset* asset = decoder->active != NULL && decoder->active->id == id ? decoder->active : decoder->ready != NULL && decoder->ready->id == id ? decoder->ready : NULL;
    if (asset != NULL) {
        int64_t* index = asset == decoder->active ? decoder->kept_index : decoder->ready_index;
        CVPixelBufferRef* pictures = asset == decoder->active ? decoder->kept_picture : decoder->ready_picture;
        int32_t places = asset == decoder->active ? KEPT_PICTURES : READY_PICTURES;
        int32_t place = -1;
        for (int32_t at = 0; at < places; at++) {
            if (pictures[at] != NULL && index[at] == decode_index) place = at;
        }
        for (int32_t at = 0; at < places && place < 0; at++) {
            if (pictures[at] == NULL) place = at;
        }
        if (place < 0) {
            place = 0;
            for (int32_t at = 1; at < places; at++) {
                if (asset->time[index[at]] < asset->time[index[place]]) place = at;
            }
        }
        if (pictures[place] != NULL) CVPixelBufferRelease(pictures[place]);
        pictures[place] = CVPixelBufferRetain(picture);
        index[place] = decode_index;
    }
    pthread_mutex_unlock(&decoder->lock);
}

static void* decode_thread(void* decoder_pointer) {
    VideoDecoder* decoder = (VideoDecoder*)decoder_pointer;
    // The request for the screen that named a file which could not be opened: it is not tried again until the
    // screen asks again.
    uint64_t unreadable = 0;
    pthread_mutex_lock(&decoder->lock);
    while (!decoder->stopping) {
        // What to do next, one sample at a time: the clip on screen first (role 0), then the clip to make ready for
        // the cut ahead (role 1). Deciding afresh before every sample is what lets a new request from the screen
        // take over at once, and lets the making-ready carry on from where it was when the screen is served.
        Asset* asset = NULL;
        int32_t role = 0;
        int64_t target = 0;
        int64_t next = 0;
        bool from_keyframe = false;
        bool wait_for_pictures = false;
        VTDecodeFrameFlags decode_flags = kVTDecodeFrame_EnableAsynchronousDecompression;
        char open_path[1024] = "";
        for (role = 0; role < 2; role++) {
            const char* path = role == 0 ? decoder->want_path : decoder->ready_path;
            if (path[0] == 0 || (role == 0 && decoder->want_serial == unreadable)) continue;
            Asset* found = NULL;
            for (int32_t slot = 0; slot < OPEN_ASSETS; slot++) {
                if (decoder->assets[slot].count > 0 && strcmp(decoder->assets[slot].path, path) == 0) found = &decoder->assets[slot];
            }
            if (found == NULL) {
                strlcpy(open_path, path, sizeof(open_path));
                break;
            }
            found->last_used = ++decoder->uses;
            if (role == 0 && decoder->active != found) {
                // The screen moved to a clip that was not made ready (video_decoder_request takes over a ready
                // one itself): the pictures kept for the clip before go. So does a clip made ready for a cut out of
                // some other clip, which the screen has now jumped away from; one named while the screen was
                // already asking for this clip is the cut ahead, and stays.
                for (int32_t at = 0; at < KEPT_PICTURES; at++) {
                    if (decoder->kept_picture[at] != NULL) CVPixelBufferRelease(decoder->kept_picture[at]);
                    decoder->kept_picture[at] = NULL;
                }
                if (strcmp(decoder->ready_from_path, found->path) != 0) {
                    for (int32_t at = 0; at < READY_PICTURES; at++) {
                        if (decoder->ready_picture[at] != NULL) CVPixelBufferRelease(decoder->ready_picture[at]);
                        decoder->ready_picture[at] = NULL;
                    }
                    decoder->ready = NULL;
                    decoder->ready_path[0] = 0;
                }
                decoder->active = found;
            }
            if (role == 1) {
                // The clip on screen needs no making ready.
                if (found == decoder->active) {
                    decoder->ready_path[0] = 0;
                    continue;
                }
                // A newer clip to make ready takes the place of the one before it.
                if (decoder->ready != found) {
                    for (int32_t at = 0; at < READY_PICTURES; at++) {
                        if (decoder->ready_picture[at] != NULL) CVPixelBufferRelease(decoder->ready_picture[at]);
                        decoder->ready_picture[at] = NULL;
                    }
                    decoder->ready = found;
                }
            }
            target = wanted_decode_index(found, role == 0 ? decoder->want_local_frame : decoder->ready_local_frame, role == 0 ? decoder->want_sample_rate : decoder->ready_sample_rate);
            bool have_target = false;
            for (int32_t at = 0; at < (role == 0 ? KEPT_PICTURES : READY_PICTURES); at++) {
                if ((role == 0 ? decoder->kept_picture[at] : decoder->ready_picture[at]) != NULL && (role == 0 ? decoder->kept_index[at] : decoder->ready_index[at]) == target) have_target = true;
            }
            if (have_target) {
                // The picture is there. A few more are decoded past it, if decoding stands at or after it.
                int64_t ahead = target + DECODED_AHEAD < found->count - 1 ? target + DECODED_AHEAD : found->count - 1;
                if (found->last_decoded < target || found->last_decoded >= ahead) continue;
                next = found->last_decoded + 1;
            } else {
                if (found->gave_no_picture == target) continue;
                int64_t keyframe = target;
                while (keyframe > 0 && !found->sync[keyframe]) keyframe -= 1;
                if (found->last_decoded >= keyframe && found->last_decoded < target) next = found->last_decoded + 1;
                else {
                    next = keyframe;
                    from_keyframe = true;
                }
                // A frame far before the target is only needed by the decoder, so no picture is asked back for it;
                // for a clip being made ready, that is every frame before the target.
                if (next < target - (role == 0 ? KEPT_BEFORE_TARGET : 0)) decode_flags |= kVTDecodeFrame_DoNotOutputFrame;
                wait_for_pictures = next == target;
            }
            asset = found;
            break;
        }

        if (open_path[0] != 0) {
            // The file is opened with the lock let go: reading its sample table and starting a decoder takes
            // milliseconds, and a screen must never wait on that.
            uint64_t asked = decoder->want_serial;
            Asset opened;
            memset(&opened, 0, sizeof(opened));
            strlcpy(opened.path, open_path, sizeof(opened.path));
            opened.file = -1;
            opened.last_decoded = -1;
            opened.gave_no_picture = -1;
            opened.id = ++decoder->opened;
            pthread_mutex_unlock(&decoder->lock);
            @autoreleasepool {
                AVURLAsset* media = [AVURLAsset URLAssetWithURL:[NSURL fileURLWithPath:@(opened.path)] options:nil];
                dispatch_semaphore_t loaded = dispatch_semaphore_create(0);
                __block AVAssetTrack* track = nil;
                [media loadTracksWithMediaType:AVMediaTypeVideo completionHandler:^(NSArray<AVAssetTrack*>* tracks, NSError* error) {
                    (void)error;
                    track = tracks.firstObject;
                    dispatch_semaphore_signal(loaded);
                }];
                dispatch_semaphore_wait(loaded, DISPATCH_TIME_FOREVER);
                AVSampleCursor* cursor = track != nil && track.canProvideSampleCursors ? [track makeSampleCursorAtFirstSampleInDecodeOrder] : nil;
                if (cursor != nil && track.formatDescriptions.count > 0) {
                    opened.timescale = track.naturalTimeScale;
                    // An mp4 with B-frames starts its samples a little after zero and an edit list moves them back,
                    // so the first frame is shown at 0. The cursor gives the samples' own times; this is the shift.
                    int64_t shift = 0;
                    for (AVAssetTrackSegment* segment in track.segments) {
                        if (!segment.empty) {
                            shift = CMTimeConvertScale(segment.timeMapping.source.start, opened.timescale, kCMTimeRoundingMethod_RoundHalfAwayFromZero).value - CMTimeConvertScale(segment.timeMapping.target.start, opened.timescale, kCMTimeRoundingMethod_RoundHalfAwayFromZero).value;
                            break;
                        }
                    }
                    int64_t room = 1024;
                    opened.time = malloc(room * sizeof(int64_t));
                    opened.duration = malloc(room * sizeof(int64_t));
                    opened.offset = malloc(room * sizeof(int64_t));
                    opened.size = malloc(room * sizeof(int32_t));
                    opened.sync = malloc(room * sizeof(uint8_t));
                    do {
                        if (opened.count == room) {
                            room *= 2;
                            opened.time = realloc(opened.time, room * sizeof(int64_t));
                            opened.duration = realloc(opened.duration, room * sizeof(int64_t));
                            opened.offset = realloc(opened.offset, room * sizeof(int64_t));
                            opened.size = realloc(opened.size, room * sizeof(int32_t));
                            opened.sync = realloc(opened.sync, room * sizeof(uint8_t));
                        }
                        opened.time[opened.count] = CMTimeConvertScale(cursor.presentationTimeStamp, opened.timescale, kCMTimeRoundingMethod_RoundHalfAwayFromZero).value - shift;
                        opened.duration[opened.count] = CMTimeConvertScale(cursor.currentSampleDuration, opened.timescale, kCMTimeRoundingMethod_RoundHalfAwayFromZero).value;
                        opened.offset[opened.count] = cursor.currentSampleStorageRange.offset;
                        opened.size[opened.count] = (int32_t)cursor.currentSampleStorageRange.length;
                        opened.sync[opened.count] = cursor.currentSampleSyncInfo.sampleIsFullSync ? 1 : 0;
                        opened.count += 1;
                    } while ([cursor stepInDecodeOrderByCount:1] == 1);

                    // The order the frames are shown in: the decode indexes sorted by time. They are nearly in order
                    // already (a B-frame sits a few places after the frame shown after it), so each one is walked
                    // back to its place.
                    opened.shown_order = malloc(opened.count * sizeof(int32_t));
                    for (int64_t index = 0; index < opened.count; index++) {
                        int64_t place = index;
                        while (place > 0 && opened.time[opened.shown_order[place - 1]] > opened.time[index]) {
                            opened.shown_order[place] = opened.shown_order[place - 1];
                            place -= 1;
                        }
                        opened.shown_order[place] = (int32_t)index;
                    }

                    opened.format = (CMVideoFormatDescriptionRef)CFRetain((__bridge CFTypeRef)track.formatDescriptions.firstObject);
                    // NV12 is what the hardware decoder makes, so asking for it costs no conversion on the frames
                    // that are only passed through on the way to the one wanted; the IOSurface lets a layer show it
                    // with no copy.
                    NSDictionary* picture_attributes = @{
                        (id)kCVPixelBufferPixelFormatTypeKey: @(kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange),
                        (id)kCVPixelBufferIOSurfacePropertiesKey: @{},
                    };
#if TARGET_OS_OSX
                    NSDictionary* decoder_specification = @{(id)kVTVideoDecoderSpecification_EnableHardwareAcceleratedVideoDecoder: @YES};
#else
                    NSDictionary* decoder_specification = nil;
#endif
                    VTDecompressionOutputCallbackRecord callback = {picture_decoded, decoder};
                    VTDecompressionSessionCreate(NULL, opened.format, (__bridge CFDictionaryRef)decoder_specification, (__bridge CFDictionaryRef)picture_attributes, &callback, &opened.session);
                    opened.file = open(opened.path, O_RDONLY);
                }
            }
            pthread_mutex_lock(&decoder->lock);
            if (opened.session == NULL || opened.file < 0 || opened.count == 0) {
                // Not a video this device can decode. For the screen, the picture on it stays and the next request
                // tries again; a clip to make ready is let go.
                if (opened.session != NULL) {
                    VTDecompressionSessionInvalidate(opened.session);
                    CFRelease(opened.session);
                }
                if (opened.format != NULL) CFRelease(opened.format);
                if (opened.file >= 0) close(opened.file);
                free(opened.time);
                free(opened.duration);
                free(opened.offset);
                free(opened.size);
                free(opened.sync);
                free(opened.shown_order);
                if (role == 0) unreadable = asked;
                else if (strcmp(decoder->ready_path, opened.path) == 0) decoder->ready_path[0] = 0;
                continue;
            }
            // Its slot: an empty one, else the one used longest ago that is neither on screen nor made ready.
            Asset* slot_for_it = NULL;
            for (int32_t slot = 0; slot < OPEN_ASSETS; slot++) {
                Asset* candidate = &decoder->assets[slot];
                if (candidate->count == 0) {
                    slot_for_it = candidate;
                    break;
                }
                if (candidate == decoder->active || candidate == decoder->ready) continue;
                if (slot_for_it == NULL || candidate->last_used < slot_for_it->last_used) slot_for_it = candidate;
            }
            if (slot_for_it->count > 0) {
                Asset closing = *slot_for_it;
                slot_for_it->count = 0;
                pthread_mutex_unlock(&decoder->lock);
                VTDecompressionSessionWaitForAsynchronousFrames(closing.session);
                VTDecompressionSessionInvalidate(closing.session);
                CFRelease(closing.session);
                CFRelease(closing.format);
                close(closing.file);
                free(closing.time);
                free(closing.duration);
                free(closing.offset);
                free(closing.size);
                free(closing.sync);
                free(closing.shown_order);
                pthread_mutex_lock(&decoder->lock);
            }
            *slot_for_it = opened;
            continue;
        }

        if (asset == NULL) {
            pthread_cond_wait(&decoder->wake, &decoder->lock);
            continue;
        }

        int64_t sample_offset = asset->offset[next];
        int32_t sample_size = asset->size[next];
        CMSampleTimingInfo timing = {
            CMTimeMake(asset->duration[next], asset->timescale),
            CMTimeMake(asset->time[next], asset->timescale),
            kCMTimeInvalid,
        };
        void* id_and_index = (void*)(uintptr_t)(((uint64_t)asset->id << 32) | (uint64_t)next);
        pthread_mutex_unlock(&decoder->lock);

        // Before starting again at a keyframe, the decoder finishes what it holds, and then the pictures held from
        // where it stood go: the new ones are earlier in time, and keeping the latest would drop them first.
        if (from_keyframe) {
            VTDecompressionSessionWaitForAsynchronousFrames(asset->session);
            pthread_mutex_lock(&decoder->lock);
            if (asset == decoder->active) {
                for (int32_t at = 0; at < KEPT_PICTURES; at++) {
                    if (decoder->kept_picture[at] != NULL) CVPixelBufferRelease(decoder->kept_picture[at]);
                    decoder->kept_picture[at] = NULL;
                }
            }
            if (asset == decoder->ready) {
                for (int32_t at = 0; at < READY_PICTURES; at++) {
                    if (decoder->ready_picture[at] != NULL) CVPixelBufferRelease(decoder->ready_picture[at]);
                    decoder->ready_picture[at] = NULL;
                }
            }
            pthread_mutex_unlock(&decoder->lock);
        }
        void* bytes = malloc(sample_size);
        CMBlockBufferRef block = NULL;
        CMSampleBufferRef sample = NULL;
        size_t sample_sizes[1] = {(size_t)sample_size};
        if (pread(asset->file, bytes, sample_size, sample_offset) == sample_size
            && CMBlockBufferCreateWithMemoryBlock(NULL, bytes, sample_size, kCFAllocatorMalloc, NULL, 0, sample_size, 0, &block) == noErr) {
            bytes = NULL;
            if (CMSampleBufferCreateReady(NULL, block, asset->format, 1, 1, &timing, 1, sample_sizes, &sample) == noErr) {
                VTDecompressionSessionDecodeFrame(asset->session, sample, decode_flags, id_and_index, NULL);
            }
        }
        if (sample != NULL) CFRelease(sample);
        if (block != NULL) CFRelease(block);
        free(bytes);
        // The target itself went in: wait until its picture is out, so the next look finds it.
        if (wait_for_pictures) VTDecompressionSessionWaitForAsynchronousFrames(asset->session);

        pthread_mutex_lock(&decoder->lock);
        asset->last_decoded = next;
        if (wait_for_pictures) {
            // The target was decoded and everything it gave is in. If its picture is not among this file's, that
            // frame cannot be decoded, and whatever is on screen stays.
            bool came = false;
            if (asset == decoder->active) {
                for (int32_t at = 0; at < KEPT_PICTURES; at++) {
                    if (decoder->kept_picture[at] != NULL && decoder->kept_index[at] == target) came = true;
                }
            }
            if (asset == decoder->ready) {
                for (int32_t at = 0; at < READY_PICTURES; at++) {
                    if (decoder->ready_picture[at] != NULL && decoder->ready_index[at] == target) came = true;
                }
            }
            if (!came && (asset == decoder->active || asset == decoder->ready)) asset->gave_no_picture = target;
        }
    }
    pthread_mutex_unlock(&decoder->lock);
    return NULL;
}

VideoDecoder* video_decoder_create(void) {
    VideoDecoder* decoder = calloc(1, sizeof(VideoDecoder));
    if (decoder == NULL) return NULL;
    pthread_mutex_init(&decoder->lock, NULL);
    pthread_cond_init(&decoder->wake, NULL);
    decoder->current_index = -1;
    if (pthread_create(&decoder->thread, NULL, decode_thread, decoder) != 0) {
        free(decoder);
        return NULL;
    }
    return decoder;
}

void video_decoder_destroy(VideoDecoder* decoder) {
    if (decoder == NULL) return;
    pthread_mutex_lock(&decoder->lock);
    decoder->stopping = true;
    pthread_cond_signal(&decoder->wake);
    pthread_mutex_unlock(&decoder->lock);
    pthread_join(decoder->thread, NULL);
    for (int32_t slot = 0; slot < OPEN_ASSETS; slot++) {
        Asset* asset = &decoder->assets[slot];
        if (asset->count == 0) continue;
        VTDecompressionSessionWaitForAsynchronousFrames(asset->session);
        VTDecompressionSessionInvalidate(asset->session);
        CFRelease(asset->session);
        CFRelease(asset->format);
        close(asset->file);
        free(asset->time);
        free(asset->duration);
        free(asset->offset);
        free(asset->size);
        free(asset->sync);
        free(asset->shown_order);
    }
    for (int32_t kept = 0; kept < KEPT_PICTURES; kept++) {
        if (decoder->kept_picture[kept] != NULL) CVPixelBufferRelease(decoder->kept_picture[kept]);
    }
    for (int32_t at = 0; at < READY_PICTURES; at++) {
        if (decoder->ready_picture[at] != NULL) CVPixelBufferRelease(decoder->ready_picture[at]);
    }
    if (decoder->current != NULL) CVPixelBufferRelease(decoder->current);
    pthread_mutex_destroy(&decoder->lock);
    pthread_cond_destroy(&decoder->wake);
    free(decoder);
}

void video_decoder_request(VideoDecoder* decoder, const char* path, int64_t local_frame, int32_t sample_rate) {
    if (decoder == NULL || path == NULL || sample_rate <= 0) return;
    pthread_mutex_lock(&decoder->lock);
    strlcpy(decoder->want_path, path, sizeof(decoder->want_path));
    decoder->want_local_frame = local_frame;
    decoder->want_sample_rate = sample_rate;
    decoder->want_serial += 1;
    if (decoder->ready != NULL && strcmp(decoder->ready->path, path) == 0) {
        // The cut is here: the clip made ready becomes the one on screen, in this call, so the screen's next look
        // already finds its picture. Its ready pictures become the kept ones; the clip before's go.
        for (int32_t at = 0; at < KEPT_PICTURES; at++) {
            if (decoder->kept_picture[at] != NULL) CVPixelBufferRelease(decoder->kept_picture[at]);
            decoder->kept_picture[at] = at < READY_PICTURES ? decoder->ready_picture[at] : NULL;
            decoder->kept_index[at] = at < READY_PICTURES ? decoder->ready_index[at] : 0;
        }
        for (int32_t at = 0; at < READY_PICTURES; at++) decoder->ready_picture[at] = NULL;
        decoder->active = decoder->ready;
        decoder->ready = NULL;
        decoder->ready_path[0] = 0;
    }
    pthread_cond_signal(&decoder->wake);
    pthread_mutex_unlock(&decoder->lock);
}

void video_decoder_prepare(VideoDecoder* decoder, const char* path, int64_t local_frame, int32_t sample_rate) {
    if (decoder == NULL || path == NULL || sample_rate <= 0) return;
    pthread_mutex_lock(&decoder->lock);
    strlcpy(decoder->ready_path, path, sizeof(decoder->ready_path));
    strlcpy(decoder->ready_from_path, decoder->want_path, sizeof(decoder->ready_from_path));
    decoder->ready_local_frame = local_frame;
    decoder->ready_sample_rate = sample_rate;
    pthread_cond_signal(&decoder->wake);
    pthread_mutex_unlock(&decoder->lock);
}

bool video_decoder_current(VideoDecoder* decoder, int32_t* width, int32_t* height, int64_t* serial, double* seconds, char* path, int32_t path_size) {
    if (decoder == NULL) return false;
    pthread_mutex_lock(&decoder->lock);
    show_wanted_if_decoded(decoder);
    bool has_picture = decoder->current != NULL;
    if (has_picture) {
        if (width != NULL) *width = (int32_t)CVPixelBufferGetWidth(decoder->current);
        if (height != NULL) *height = (int32_t)CVPixelBufferGetHeight(decoder->current);
        if (serial != NULL) *serial = decoder->current_serial;
        if (seconds != NULL) *seconds = decoder->current_seconds;
        if (path != NULL && path_size > 0) strlcpy(path, decoder->current_path, (size_t)path_size);
    }
    pthread_mutex_unlock(&decoder->lock);
    return has_picture;
}

CVPixelBufferRef video_decoder_retain_current(VideoDecoder* decoder, int64_t* serial) {
    if (decoder == NULL) return NULL;
    pthread_mutex_lock(&decoder->lock);
    show_wanted_if_decoded(decoder);
    CVPixelBufferRef picture = decoder->current == NULL ? NULL : CVPixelBufferRetain(decoder->current);
    if (serial != NULL) *serial = decoder->current_serial;
    pthread_mutex_unlock(&decoder->lock);
    return picture;
}

int64_t video_decoder_copy_current(VideoDecoder* decoder, uint8_t* pixels, int32_t row_bytes, int32_t width, int32_t height) {
    if (decoder == NULL || pixels == NULL) return -1;
    int64_t serial = -1;
    CVPixelBufferRef picture = video_decoder_retain_current(decoder, &serial);
    if (picture == NULL) return -1;
    if ((int32_t)CVPixelBufferGetWidth(picture) != width || (int32_t)CVPixelBufferGetHeight(picture) != height || row_bytes < width * 4) {
        CVPixelBufferRelease(picture);
        return -1;
    }
    // NV12 to BGRA with Accelerate, by the matrix the picture names: BT.601 when it says so, else BT.709, the one
    // HD video uses. Video range, as the decoder was asked for.
    static vImage_YpCbCrToARGB to_argb_709;
    static vImage_YpCbCrToARGB to_argb_601;
    static dispatch_once_t made;
    dispatch_once(&made, ^{
        vImage_YpCbCrPixelRange video_range = {16, 128, 235, 240, 255, 0, 255, 0};
        vImageConvert_YpCbCrToARGB_GenerateConversion(kvImage_YpCbCrToARGBMatrix_ITU_R_709_2, &video_range, &to_argb_709, kvImage420Yp8_CbCr8, kvImageARGB8888, kvImageNoFlags);
        vImageConvert_YpCbCrToARGB_GenerateConversion(kvImage_YpCbCrToARGBMatrix_ITU_R_601_4, &video_range, &to_argb_601, kvImage420Yp8_CbCr8, kvImageARGB8888, kvImageNoFlags);
    });
    CFTypeRef matrix = CVBufferCopyAttachment(picture, kCVImageBufferYCbCrMatrixKey, NULL);
    bool is_601 = matrix != NULL && CFEqual(matrix, kCVImageBufferYCbCrMatrix_ITU_R_601_4);
    if (matrix != NULL) CFRelease(matrix);
    CVPixelBufferLockBaseAddress(picture, kCVPixelBufferLock_ReadOnly);
    vImage_Buffer luma = {CVPixelBufferGetBaseAddressOfPlane(picture, 0), CVPixelBufferGetHeightOfPlane(picture, 0), CVPixelBufferGetWidthOfPlane(picture, 0), CVPixelBufferGetBytesPerRowOfPlane(picture, 0)};
    vImage_Buffer chroma = {CVPixelBufferGetBaseAddressOfPlane(picture, 1), CVPixelBufferGetHeightOfPlane(picture, 1), CVPixelBufferGetWidthOfPlane(picture, 1), CVPixelBufferGetBytesPerRowOfPlane(picture, 1)};
    vImage_Buffer bgra = {pixels, (vImagePixelCount)height, (vImagePixelCount)width, (size_t)row_bytes};
    // vImage writes ARGB; this order of its four bytes is BGRA.
    uint8_t bgra_order[4] = {3, 2, 1, 0};
    vImage_Error converted = vImageConvert_420Yp8_CbCr8ToARGB8888(&luma, &chroma, &bgra, is_601 ? &to_argb_601 : &to_argb_709, bgra_order, 255, kvImageNoFlags);
    CVPixelBufferUnlockBaseAddress(picture, kCVPixelBufferLock_ReadOnly);
    CVPixelBufferRelease(picture);
    return converted == kvImageNoError ? serial : -1;
}
