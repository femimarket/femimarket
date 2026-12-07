#!/bin/sh
# libmedia.dylib for the desktop app on a Mac: the sound engine, the sound-file decoder and the mp4 decoder with
# their JNI functions, for Apple silicon and Intel in one file. It goes into the JVM target's resources, so it ships
# inside the app's jar and UiMediaEngine.jvm.kt loads it from there.
#   sh app/shared/src/nativeInterop/media/build_macos.sh
set -e
cd "$(dirname "$0")"
java_home=$(/usr/libexec/java_home)
out=../../jvmMain/resources/natives
mkdir -p "$out"
clang -O2 -std=c11 -fobjc-arc -mmacosx-version-min=12.0 -arch arm64 -arch x86_64 -dynamiclib \
    -I"$java_home/include" -I"$java_home/include/darwin" \
    -o "$out/libmedia.dylib" \
    audio_engine.c audio_engine_jni.c audio_decode.c media_jni.c video_decoder_apple.m \
    -framework Foundation -framework AVFoundation -framework CoreMedia -framework CoreVideo -framework VideoToolbox \
    -framework Accelerate -framework CoreAudio -framework AudioToolbox -framework CoreFoundation
lipo -info "$out/libmedia.dylib"
