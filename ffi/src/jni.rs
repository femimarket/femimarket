//! JVM/Android JNI shim over `metadata-core`.
//!
//! Each `extern "system"` function maps 1:1 to the Kotlin `external` methods of
//! `market.femi.Ffi`. The JNI symbol name encodes
//! the fully-qualified class: `Java_<pkg with _>_Ffi_<method>`.
//!
//! Edition 2024: `no_mangle` must be spelled `#[unsafe(no_mangle)]`.
//!
//! CONSOLIDATION NOTE: this module was folded VERBATIM from the former
//! `metadata-jni` crate. Its function bodies call portable ops via
//! fully-qualified paths (`crate::id3_ops::read_id3(..)`); no glob
//! re-exports are used.

use jni::objects::{JByteArray, JClass, JString};
use jni::sys::{jboolean, jdouble, jint, jlong, jstring};
use jni::JNIEnv;

// The stateful audio engine, reached through the flat crate module (`audio_ops`,
// re-exported at the crate root). The audio transport methods folded in at the
// bottom of this file box an `AudioEngine` and pass its raw pointer back and forth
// as a `jlong` handle — the same ONE `market.femi.Ffi` JNI class now
// carries BOTH the stateless metadata calls AND the stateful audio transport.
use crate::audio_ops::AudioEngine;

// ── marshalling helpers (the ONLY FFI-aware code) ────────────────────────────

/// `Option<String>` -> a Java `String` reference, or Java `null` for `None`.
fn opt_string_to_jstring(env: &mut JNIEnv, value: Option<String>) -> jstring {
    match value {
        Some(s) => env
            .new_string(s)
            .map(|j| j.into_raw())
            .unwrap_or(std::ptr::null_mut()),
        None => std::ptr::null_mut(),
    }
}

/// Read a Java `byte[]` into a Rust `Vec<u8>` (empty on any failure — the core
/// treats empty/garbage input as "no tag", matching the web behaviour).
fn bytes_of(env: &mut JNIEnv, input: &JByteArray) -> Vec<u8> {
    env.convert_byte_array(input).unwrap_or_default()
}

/// Read a Java `String` into a Rust `String`.
fn string_of(env: &mut JNIEnv, input: &JString) -> String {
    match env.get_string(input) {
        Ok(js) => js.into(),
        Err(_) => String::new(),
    }
}

// ── hcl (src/hcl_ops.rs) ──────────────────────────────────────────────────────

/// HCL text in, the page's tree out as its JSON text. A text that is not a page throws a `RuntimeException` that
/// carries the line and the parser's own words, and returns `null`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_market_femi_Ffi_hclToAst<'l>(
    mut env: JNIEnv<'l>,
    _class: JClass<'l>,
    text: JString<'l>,
) -> jstring {
    let source = string_of(&mut env, &text);
    match crate::hcl_ops::to_ast(&source) {
        Ok(tree) => opt_string_to_jstring(&mut env, String::from_utf8(tree).ok()),
        Err(message) => {
            let _ = env.throw_new("java/lang/RuntimeException", message);
            std::ptr::null_mut()
        }
    }
}

// ── infer (metadata-core/src/infer_ops.rs) ────────────────────────────────────

#[unsafe(no_mangle)]
pub extern "system" fn Java_market_femi_Ffi_inferExtension<'l>(
    mut env: JNIEnv<'l>,
    _class: JClass<'l>,
    input: JByteArray<'l>,
) -> jstring {
    let bytes = bytes_of(&mut env, &input);
    opt_string_to_jstring(&mut env, crate::infer_ops::read_extension(&bytes))
}

// ── audio engine transport (folded in from the former `src/audio/jni.rs`) ─────
//
// SCAFFOLD (M0/U01). The audio engine no longer has its own JNI class: the crate
// consolidation gives ONE native crate with ONE JNI class, `market.femi.Ffi`,
// that carries BOTH the stateless metadata calls AND these stateful
// audio transport methods — the same class that already owns the
// `decodeTo16kMonoF32` decode-to-PCM method (ANCHOR §5). Every `extern "system"`
// function therefore maps 1:1 to a Kotlin `external` method of
// `market.femi.Ffi`, and the JNI symbol name encodes that class:
// `Java_market_femi_Ffi_<method>`.
//
// The engine is STATEFUL: `new` boxes an `AudioEngine` and returns its raw
// pointer as a `jlong` handle; every later call receives that handle back and
// reconstructs a `&mut AudioEngine` from it; `free` drops it. All time
// args/returns are f64 SECONDS. Bodies delegate to the portable engine, whose
// operational methods are `todo!()` until M4 — the shim itself is complete so the
// symbols export and the host cdylib links.

// ── handle marshalling (the ONLY FFI-aware code) ─────────────────────────────

/// Reconstruct a mutable engine reference from the opaque `jlong` handle.
///
/// # Safety
/// `handle` must be a non-zero pointer previously returned by `new` and not
/// yet passed to `free`. The JNI boundary cannot enforce this; the Kotlin
/// `Ffi` actual owns the handle's lifetime.
unsafe fn engine_from<'a>(handle: jlong) -> &'a mut AudioEngine {
    unsafe { &mut *(handle as *mut AudioEngine) }
}

// ── lifecycle ────────────────────────────────────────────────────────────────

/// Construct an engine and return its opaque handle. REAL (does not panic) so the
/// Kotlin actual gets a usable handle in the scaffold.
#[unsafe(no_mangle)]
pub extern "system" fn Java_market_femi_Ffi_audNew<'l>(
    _env: JNIEnv<'l>,
    _class: JClass<'l>,
) -> jlong {
    Box::into_raw(Box::new(AudioEngine::new())) as jlong
}

/// Drop the engine behind `handle` (no-op on a null handle).
#[unsafe(no_mangle)]
pub extern "system" fn Java_market_femi_Ffi_audFree<'l>(
    _env: JNIEnv<'l>,
    _class: JClass<'l>,
    handle: jlong,
) {
    if handle != 0 {
        // Reclaim ownership of the box and let it drop.
        unsafe { drop(Box::from_raw(handle as *mut AudioEngine)) };
    }
}

// ── load ─────────────────────────────────────────────────────────────────────

/// Decode a `byte[]` into a sound slot; returns the slot id as a `jlong`.
#[unsafe(no_mangle)]
pub extern "system" fn Java_market_femi_Ffi_audLoad<'l>(
    mut env: JNIEnv<'l>,
    _class: JClass<'l>,
    handle: jlong,
    bytes: JByteArray<'l>,
) -> jdouble {
    let engine = unsafe { engine_from(handle) };
    let data = env.convert_byte_array(&bytes).unwrap_or_default();
    match engine.load_bytes(&data) {
        Ok(duration) => duration,
        Err(e) => panic!("audLoad failed: {e}"),
    }
}

// ── transport (all time args are f64 SECONDS) ────────────────────────────────

#[unsafe(no_mangle)]
pub extern "system" fn Java_market_femi_Ffi_audPlay<'l>(
    _env: JNIEnv<'l>,
    _class: JClass<'l>,
    handle: jlong,
    from_sec: jdouble,
) {
    let engine = unsafe { engine_from(handle) };
    engine.play(from_sec);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_market_femi_Ffi_audPause<'l>(
    _env: JNIEnv<'l>,
    _class: JClass<'l>,
    handle: jlong,
) {
    let engine = unsafe { engine_from(handle) };
    engine.pause();
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_market_femi_Ffi_audResume<'l>(
    _env: JNIEnv<'l>,
    _class: JClass<'l>,
    handle: jlong,
) {
    let engine = unsafe { engine_from(handle) };
    engine.resume();
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_market_femi_Ffi_audSeekTo<'l>(
    _env: JNIEnv<'l>,
    _class: JClass<'l>,
    handle: jlong,
    sec: jdouble,
) {
    let engine = unsafe { engine_from(handle) };
    engine.seek_to(sec);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_market_femi_Ffi_audSeekBy<'l>(
    _env: JNIEnv<'l>,
    _class: JClass<'l>,
    handle: jlong,
    sec: jdouble,
) {
    let engine = unsafe { engine_from(handle) };
    engine.seek_by(sec);
}

// ── loop region (seconds) ────────────────────────────────────────────────────

#[unsafe(no_mangle)]
pub extern "system" fn Java_market_femi_Ffi_audSetLoop<'l>(
    _env: JNIEnv<'l>,
    _class: JClass<'l>,
    handle: jlong,
    a_sec: jdouble,
    b_sec: jdouble,
) {
    let engine = unsafe { engine_from(handle) };
    engine.set_loop(a_sec, b_sec);
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_market_femi_Ffi_audClearLoop<'l>(
    _env: JNIEnv<'l>,
    _class: JClass<'l>,
    handle: jlong,
) {
    let engine = unsafe { engine_from(handle) };
    engine.clear_loop();
}

// ── poll/pull readouts (the FrameClock loop calls these per tick) ────────────

#[unsafe(no_mangle)]
pub extern "system" fn Java_market_femi_Ffi_audPosition<'l>(
    _env: JNIEnv<'l>,
    _class: JClass<'l>,
    handle: jlong,
) -> jdouble {
    let engine = unsafe { engine_from(handle) };
    engine.position()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_market_femi_Ffi_audState<'l>(
    _env: JNIEnv<'l>,
    _class: JClass<'l>,
    handle: jlong,
) -> jint {
    let engine = unsafe { engine_from(handle) };
    engine.state() as jint
}

// ── codec frame extraction (JNI) ──────────────────────────────────────────────

#[unsafe(no_mangle)]
pub extern "system" fn Java_market_femi_Ffi_codecExtractRgba<'l>(
    mut _env: JNIEnv<'l>,
    _class: JClass<'l>,
    input_path: JString<'l>,
    output_path: JString<'l>,
) {
    let input_path = string_of(&mut _env, &input_path);
    let output_path = string_of(&mut _env, &output_path);
    crate::codec_ops::extract_video_to_rgba(&input_path, &output_path);
}

// ── offline decode (JNI — symphonia+rubato, U51). ──
// Decodes inputPath to headerless little-endian interleaved f32 PCM, 16000 Hz mono,
// written to outPcmPath. Returns the PCM byte count; NEGATIVE means error.
#[unsafe(no_mangle)]
pub extern "system" fn Java_market_femi_Ffi_audDecodeTo16kMonoF32<'l>(
    mut env: JNIEnv<'l>,
    _class: JClass<'l>,
    input_path: JString<'l>,
    out_pcm_path: JString<'l>,
) -> jlong {
    let input_path = string_of(&mut env, &input_path);
    let out_pcm_path = string_of(&mut env, &out_pcm_path);
    // M4: real decode-to-PCM via symphonia + rubato resampler.
    let _ = (input_path, out_pcm_path);
    -1
}

// ── the metadata calls (src/id3_ops.rs, src/xmp_ops.rs) ───────────────────
//
// The reader's metadata calls, each one function of id3_ops or xmp_ops under its own name. Each takes the file's
// path: Rust opens the file, reads only the part that holds the metadata, and for a write puts the file with its new
// metadata into `<path>.new` and renames that over the file. A failure throws a `RuntimeException` that carries the
// function's own words.

#[unsafe(no_mangle)]
pub extern "system" fn Java_market_femi_Ffi_readId3<'l>(mut env: JNIEnv<'l>, _class: JClass<'l>, path: JString<'l>) -> jstring {
    let path = string_of(&mut env, &path);
    match crate::id3_ops::read_id3(&path) {
        Ok(json) => opt_string_to_jstring(&mut env, Some(json)),
        Err(message) => {
            let _ = env.throw_new("java/lang/RuntimeException", message);
            std::ptr::null_mut()
        }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_market_femi_Ffi_writeId3<'l>(mut env: JNIEnv<'l>, _class: JClass<'l>, path: JString<'l>, patch: JString<'l>) {
    let path = string_of(&mut env, &path);
    let patch = string_of(&mut env, &patch);
    if let Err(message) = crate::id3_ops::write_id3(&path, &patch) {
        let _ = env.throw_new("java/lang/RuntimeException", message);
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_market_femi_Ffi_readXmp<'l>(mut env: JNIEnv<'l>, _class: JClass<'l>, path: JString<'l>) -> jstring {
    let path = string_of(&mut env, &path);
    match crate::xmp_ops::read_xmp(&path) {
        Ok(xml) => opt_string_to_jstring(&mut env, Some(xml)),
        Err(message) => {
            let _ = env.throw_new("java/lang/RuntimeException", message);
            std::ptr::null_mut()
        }
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_market_femi_Ffi_writeXmp<'l>(mut env: JNIEnv<'l>, _class: JClass<'l>, path: JString<'l>, namespace: JString<'l>, key: JString<'l>, value: JString<'l>) {
    let path = string_of(&mut env, &path);
    let namespace = string_of(&mut env, &namespace);
    let key = string_of(&mut env, &key);
    let value = string_of(&mut env, &value);
    if let Err(message) = crate::xmp_ops::write_xmp(&path, &namespace, &key, &value) {
        let _ = env.throw_new("java/lang/RuntimeException", message);
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_market_femi_Ffi_deleteXmp<'l>(mut env: JNIEnv<'l>, _class: JClass<'l>, path: JString<'l>, namespace: JString<'l>, key: JString<'l>) {
    let path = string_of(&mut env, &path);
    let namespace = string_of(&mut env, &namespace);
    let key = string_of(&mut env, &key);
    if let Err(message) = crate::xmp_ops::delete_xmp(&path, &namespace, &key) {
        let _ = env.throw_new("java/lang/RuntimeException", message);
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_market_femi_Ffi_extractId3Picture<'l>(mut env: JNIEnv<'l>, _class: JClass<'l>, path: JString<'l>, kind: JString<'l>, out_path: JString<'l>) {
    let path = string_of(&mut env, &path);
    let kind = string_of(&mut env, &kind);
    let out_path = string_of(&mut env, &out_path);
    if let Err(message) = crate::id3_ops::extract_id3_picture(&path, &kind, &out_path) {
        let _ = env.throw_new("java/lang/RuntimeException", message);
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_market_femi_Ffi_extractId3Object<'l>(mut env: JNIEnv<'l>, _class: JClass<'l>, path: JString<'l>, description: JString<'l>, out_path: JString<'l>) {
    let path = string_of(&mut env, &path);
    let description = string_of(&mut env, &description);
    let out_path = string_of(&mut env, &out_path);
    if let Err(message) = crate::id3_ops::extract_id3_object(&path, &description, &out_path) {
        let _ = env.throw_new("java/lang/RuntimeException", message);
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_market_femi_Ffi_embedId3Picture<'l>(mut env: JNIEnv<'l>, _class: JClass<'l>, path: JString<'l>, in_path: JString<'l>, mime: JString<'l>, kind: JString<'l>, description: JString<'l>) {
    let path = string_of(&mut env, &path);
    let in_path = string_of(&mut env, &in_path);
    let mime = string_of(&mut env, &mime);
    let kind = string_of(&mut env, &kind);
    let description = string_of(&mut env, &description);
    if let Err(message) = crate::id3_ops::embed_id3_picture(&path, &in_path, &mime, &kind, &description) {
        let _ = env.throw_new("java/lang/RuntimeException", message);
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_market_femi_Ffi_embedId3Object<'l>(mut env: JNIEnv<'l>, _class: JClass<'l>, path: JString<'l>, in_path: JString<'l>, mime: JString<'l>, file_name: JString<'l>, description: JString<'l>) {
    let path = string_of(&mut env, &path);
    let in_path = string_of(&mut env, &in_path);
    let mime = string_of(&mut env, &mime);
    let file_name = string_of(&mut env, &file_name);
    let description = string_of(&mut env, &description);
    if let Err(message) = crate::id3_ops::embed_id3_object(&path, &in_path, &mime, &file_name, &description) {
        let _ = env.throw_new("java/lang/RuntimeException", message);
    }
}
