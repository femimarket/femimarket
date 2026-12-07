#!/bin/sh
# libmedia.a for the iOS app: the sound engine, the sound-file decoder, the mp4 decoder and the view that shows its
# pictures, once for a phone and once for the simulator on Apple silicon. The shared module's "media" cinterop
# (src/nativeInterop/cinterop/media.def) links the one for the target being built.
#   sh app/shared/src/nativeInterop/media/build_ios.sh
set -e
cd "$(dirname "$0")"
for sdk in iphoneos iphonesimulator; do
    target=arm64-apple-ios18.2
    if [ "$sdk" = iphonesimulator ]; then target=arm64-apple-ios18.2-simulator; fi
    mkdir -p "build/$sdk"
    for source in audio_engine.c audio_decode.c video_decoder_apple.m video_view_ios.m; do
        # miniaudio talks to AVAudioSession on iOS, so the C files that hold it are compiled as Objective-C there.
        xcrun -sdk "$sdk" clang -O2 -fobjc-arc -x objective-c -target "$target" -c "$source" -o "build/$sdk/${source%.*}.o"
    done
    rm -f "build/$sdk/libmedia.a"
    xcrun -sdk "$sdk" ar rcs "build/$sdk/libmedia.a" "build/$sdk/audio_engine.o" "build/$sdk/audio_decode.o" "build/$sdk/video_decoder_apple.o" "build/$sdk/video_view_ios.o"
    rm "build/$sdk"/*.o
    lipo -info "build/$sdk/libmedia.a"
done
