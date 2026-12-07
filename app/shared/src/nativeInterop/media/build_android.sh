#!/usr/bin/env bash
# Builds libmedia.so for Android: the C sound engine (audio_engine.c, with miniaudio inside it), its JNI bridge
# (audio_engine_jni.c) and the sound file decoder (audio_decode_jni.c), with the NDK's own clang, once per ABI, into
# app/shared/src/androidMain/jniLibs/<abi>/, beside libffi.so, where the app's Android build already packs native
# libraries from (System.loadLibrary("media")).
#
# miniaudio opens AAudio or OpenSL|ES itself at run time, so neither is linked here. The NDK aligns the library for
# 16 KB pages by default.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
JNI_LIBS="$HERE/../../androidMain/jniLibs"
NDK="${ANDROID_NDK_HOME:-$HOME/Library/Android/sdk/ndk/30.0.14904198}"
CLANG_DIR="$(echo "$NDK"/toolchains/llvm/prebuilt/*/bin)"

# The app's minSdk is 24 (gradle/libs.versions.toml), so each clang is the API 24 one.
ANDROID_PAIRS=(
  aarch64-linux-android24:arm64-v8a
  armv7a-linux-androideabi24:armeabi-v7a
  x86_64-linux-android24:x86_64
)

for pair in "${ANDROID_PAIRS[@]}"; do
  clang="${pair%%:*}-clang"
  abi="${pair##*:}"
  mkdir -p "$JNI_LIBS/$abi"
  "$CLANG_DIR/$clang" -shared -fPIC -O2 -Wall \
    "$HERE/audio_engine.c" "$HERE/audio_engine_jni.c" "$HERE/audio_decode_jni.c" \
    -o "$JNI_LIBS/$abi/libmedia.so" -lm -ldl -llog
  echo "✓ android  → $JNI_LIBS/$abi/libmedia.so"
done
