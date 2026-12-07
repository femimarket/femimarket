// The proof of the native engine on its own, with no Kotlin and no screen: the mp4 decoder's accuracy and speed, the
// decoder following the sound engine's clock through the 8 made-up clips, and the clock itself.
//   media_test <folder holding shot_01.mp4 … shot_08.mp4>
// Every frame of the clips carries its number in 8 squares along the bottom (square k at x = 40 + 60k, y = 1010,
// 50 x 60, white when bit k is set), so a decoded picture says which frame it is. No sound is heard: the clip the
// engine plays is silence.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>
#include "../audio_engine.h"
#include "../video_decoder.h"

static const int clip_seconds[8] = {4, 3, 5, 4, 6, 3, 4, 3};
static char clip_path[8][1024];

static double now_ms(void) {
    struct timespec time;
    clock_gettime(CLOCK_MONOTONIC, &time);
    return time.tv_sec * 1000.0 + time.tv_nsec / 1000000.0;
}

// Waits until the decoder's current picture is that frame of that clip; the milliseconds it took, or -1 after 5 s.
static double wait_for(VideoDecoder* decoder, int clip, long frame) {
    double started = now_ms();
    while (now_ms() - started < 5000.0) {
        double seconds = 0;
        char path[1024] = "";
        if (video_decoder_current(decoder, NULL, NULL, NULL, &seconds, path, sizeof(path)) && strcmp(path, clip_path[clip]) == 0 && (long)(seconds * 24.0 + 0.5) == frame) return now_ms() - started;
        usleep(100);
    }
    return -1;
}

static int compare_doubles(const void* left, const void* right) {
    double a = *(const double*)left;
    double b = *(const double*)right;
    return a < b ? -1 : a > b ? 1 : 0;
}

static void print_latency(const char* name, double* values, int count) {
    qsort(values, count, sizeof(double), compare_doubles);
    printf("  %-44s n=%-3d p50 %7.2f ms   p95 %7.2f ms   max %7.2f ms\n", name, count, values[count / 2], values[(count * 95) / 100], values[count - 1]);
}

int main(int argc, char** argv) {
    if (argc < 2) {
        printf("media_test <media folder>\n");
        return 2;
    }
    for (int clip = 0; clip < 8; clip++) snprintf(clip_path[clip], sizeof(clip_path[clip]), "%s/shot_0%d.mp4", argv[1], clip + 1);
    srand(7);
    int failed = 0;
    VideoDecoder* decoder = video_decoder_create();
    uint8_t* pixels = malloc(1920 * 1080 * 4);

    // a) accuracy: 300 random times across the 8 clips; the squares in the decoded picture must spell the frame.
    int right = 0;
    for (int trial = 0; trial < 300; trial++) {
        int clip = rand() % 8;
        long local_frame = rand() % (clip_seconds[clip] * 48000);
        long expected = local_frame / 2000;
        video_decoder_request(decoder, clip_path[clip], local_frame, 48000);
        if (wait_for(decoder, clip, expected) < 0) continue;
        if (video_decoder_copy_current(decoder, pixels, 1920 * 4, 1920, 1080) < 0) continue;
        long spelled = 0;
        for (int bit = 0; bit < 8; bit++) {
            if (pixels[(1040 * 1920 + 65 + 60 * bit) * 4] > 128) spelled |= 1 << bit;
        }
        if (spelled == expected) right++;
    }
    printf("a) frame accuracy: %d / 300 right\n", right);
    if (right != 300) failed = 1;

    // b) scrub latency: from the request to that exact frame being the current picture.
    printf("b) scrub latency\n");
    double forward[100], back[100], inside[100], first_open[40], already_open[100];
    for (int trial = 0; trial < 100; trial++) {
        int clip = rand() % 8;
        long frames = clip_seconds[clip] * 24;
        long step = 1 + rand() % 12;
        long from = rand() % (frames - step);
        video_decoder_request(decoder, clip_path[clip], from * 2000, 48000);
        wait_for(decoder, clip, from);
        usleep(30000);
        video_decoder_request(decoder, clip_path[clip], (from + step) * 2000, 48000);
        forward[trial] = wait_for(decoder, clip, from + step);
        if (forward[trial] < 0) failed = 1;
    }
    print_latency("step forward 1..12 frames", forward, 100);
    for (int trial = 0; trial < 100; trial++) {
        int clip = rand() % 8;
        long frames = clip_seconds[clip] * 24;
        long step = 1 + rand() % 12;
        long from = step + rand() % (frames - step);
        video_decoder_request(decoder, clip_path[clip], from * 2000, 48000);
        wait_for(decoder, clip, from);
        usleep(30000);
        video_decoder_request(decoder, clip_path[clip], (from - step) * 2000, 48000);
        back[trial] = wait_for(decoder, clip, from - step);
        if (back[trial] < 0) failed = 1;
    }
    print_latency("step back 1..12 frames", back, 100);
    for (int trial = 0; trial < 100; trial++) {
        int clip = trial / 13 % 8;
        long frames = clip_seconds[clip] * 24;
        long from = rand() % frames;
        long to = rand() % frames;
        video_decoder_request(decoder, clip_path[clip], from * 2000, 48000);
        wait_for(decoder, clip, from);
        usleep(30000);
        video_decoder_request(decoder, clip_path[clip], to * 2000, 48000);
        inside[trial] = wait_for(decoder, clip, to);
        if (inside[trial] < 0) failed = 1;
    }
    print_latency("random jump inside a clip", inside, 100);
    // The decoder keeps 4 files open, so going round all 8 opens each one afresh.
    for (int trial = 0; trial < 40; trial++) {
        int clip = trial % 8;
        long to = rand() % (clip_seconds[clip] * 24);
        usleep(30000);
        video_decoder_request(decoder, clip_path[clip], to * 2000, 48000);
        first_open[trial] = wait_for(decoder, clip, to);
        if (first_open[trial] < 0) failed = 1;
    }
    print_latency("jump to another clip, first open", first_open, 40);
    for (int trial = 0; trial < 100; trial++) {
        int clip = trial % 3;
        long to = rand() % (clip_seconds[clip] * 24);
        usleep(30000);
        video_decoder_request(decoder, clip_path[clip], to * 2000, 48000);
        already_open[trial] = wait_for(decoder, clip, to);
        if (already_open[trial] < 0) failed = 1;
    }
    print_latency("jump to another clip, already open", already_open + 3, 97);
    // The same two kinds of jump landing on the other clip's first frame, as a cut in playback does.
    double cut_first[40], cut_open[100];
    for (int trial = 0; trial < 40; trial++) {
        int clip = (trial + 3) % 8;
        usleep(30000);
        video_decoder_request(decoder, clip_path[clip], 0, 48000);
        cut_first[trial] = wait_for(decoder, clip, 0);
    }
    print_latency("first frame of another clip, first open", cut_first, 40);
    for (int trial = 0; trial < 100; trial++) {
        int clip = 3 + trial % 3;
        usleep(30000);
        video_decoder_request(decoder, clip_path[clip], 0, 48000);
        cut_open[trial] = wait_for(decoder, clip, 0);
    }
    print_latency("first frame of another clip, already open", cut_open + 3, 97);

    // d) the sound engine's clock, on a clip of silence the length of the timeline.
    AudioEngineContext* engine = audio_engine_create();
    if (engine == NULL) {
        printf("d) audio clock: the sound device could not be opened\n");
        return 1;
    }
    float* silence = calloc(32 * 48000 * 2, sizeof(float));
    audio_engine_add_clip(engine, 1, 0, silence, 32 * 48000);
    audio_engine_play(engine);
    usleep(300000);
    long long ticks_before = audio_engine_get_current_frame(engine);
    double clock_started = now_ms();
    usleep(3000000);
    long long ticks_after = audio_engine_get_current_frame(engine);
    double ticks_per_second = (ticks_after - ticks_before) / ((now_ms() - clock_started) / 1000.0);
    audio_engine_pause(engine);
    usleep(100000);
    long long held_before = audio_engine_get_current_frame(engine);
    usleep(300000);
    long long held_after = audio_engine_get_current_frame(engine);
    audio_engine_seek(engine, 96000);
    long long paused_seek = audio_engine_get_current_frame(engine);
    audio_engine_play(engine);
    usleep(200000);
    audio_engine_seek(engine, 480000);
    usleep(100000);
    long long playing_seek = audio_engine_get_current_frame(engine);
    audio_engine_pause(engine);
    printf("d) audio clock: %.0f ticks per second while playing; pause holds: %s; seek while paused lands: %s; seek while playing lands: %s (%.0f ms after the target, read 100 ms later)\n",
        ticks_per_second, held_before == held_after ? "yes" : "no", paused_seek == 96000 ? "yes" : "no",
        playing_seek >= 480000 && playing_seek < 480000 + 14400 ? "yes" : "no", (playing_seek - 480000) / 48.0);
    if (ticks_per_second < 47500 || ticks_per_second > 48500 || held_before != held_after || paused_seek != 96000 || playing_seek < 480000 || playing_seek >= 480000 + 14400) failed = 1;

    // c) playback: the timeline's 8 clips back to back for 32 s, the decoder asked 60 times a second for the frame
    // under the sound engine's clock, exactly as VideoEngine.onScreenRefresh does: ask for the frame under the clock,
    // name the clip whose cut is within 500 ms (once per clip), then read at once. The first pass leaves the naming
    // out, to show what it changes.
    for (int pass = 0; pass < 2; pass++) {
        usleep(200000);
        audio_engine_seek(engine, 0);
        audio_engine_play(engine);
        int samples = 0, right_samples = 0, cut_late[8] = {0}, clip_reached[8] = {0}, last_prepared = -1;
        double worst_late_ms = 0;
        double next_sample = now_ms();
        while (1) {
            long long tick = audio_engine_get_current_frame(engine);
            if (tick >= 32LL * 48000) break;
            int clip = 0;
            long long clip_start = 0;
            while (tick >= clip_start + clip_seconds[clip] * 48000LL) {
                clip_start += clip_seconds[clip] * 48000LL;
                clip++;
            }
            long local_frame = (long)(tick - clip_start);
            long expected = local_frame / 2000;
            video_decoder_request(decoder, clip_path[clip], local_frame, 48000);
            if (pass == 1 && clip < 7 && clip_start + clip_seconds[clip] * 48000LL <= tick + 24000 && last_prepared != clip + 1) {
                video_decoder_prepare(decoder, clip_path[clip + 1], 0, 48000);
                last_prepared = clip + 1;
            }
            double seconds = 0;
            char path[1024] = "";
            int shows_right = video_decoder_current(decoder, NULL, NULL, NULL, &seconds, path, sizeof(path)) && strcmp(path, clip_path[clip]) == 0 && (long)(seconds * 24.0 + 0.5) == expected;
            samples++;
            if (shows_right) {
                right_samples++;
                clip_reached[clip] = 1;
            } else {
                // How long the right frame has been due.
                double late_ms = (local_frame - expected * 2000) / 48.0;
                if (!clip_reached[clip]) cut_late[clip]++;
                if (late_ms > worst_late_ms) worst_late_ms = late_ms;
            }
            next_sample += 1000.0 / 60.0;
            double sleep_ms = next_sample - now_ms();
            if (sleep_ms > 0) usleep((useconds_t)(sleep_ms * 1000.0));
        }
        audio_engine_pause(engine);
        printf("c) playback %s: %d of %d samples show the right frame (%.1f%%); worst lateness %.1f ms; samples late at each cut:",
            pass == 0 ? "without prepare" : "with prepare 500 ms before each cut", right_samples, samples, 100.0 * right_samples / samples, worst_late_ms);
        for (int clip = 1; clip < 8; clip++) printf(" %d", cut_late[clip]);
        printf("\n");
        if (pass == 1) {
            for (int clip = 1; clip < 8; clip++) if (cut_late[clip] != 0) failed = 1;
        }
    }

    audio_engine_destroy(engine);
    video_decoder_destroy(decoder);
    free(silence);
    free(pixels);
    printf(failed ? "FAILED\n" : "PASSED\n");
    return failed;
}
