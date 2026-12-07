use wasm_bindgen::prelude::*;
use crate::audio_ops::AudioEngine;

// ── hcl (src/hcl_ops.rs) ──────────────────────────────────────────────────────

/// HCL text in, the page's tree out as its JSON text. A text that is not a page throws an `Error` that carries the
/// line and the parser's own words.
#[wasm_bindgen]
pub fn hcl_to_ast(text: &str) -> Result<String, JsError> {
    let tree = crate::hcl_ops::to_ast(text).map_err(|message| JsError::new(&message))?;
    String::from_utf8(tree).map_err(|_| JsError::new("the tree is not utf-8"))
}

// ── infer ────────────────────────────────────────────────────────────────────

#[wasm_bindgen]
pub fn inf_read_extension(bytes: &[u8]) -> Option<String> {
    crate::infer_ops::read_extension(bytes)
}

// ── audio engine handle marshalling ──────────────────────────────────────────

/// Reconstruct a mutable engine reference from the opaque `i64` handle.
unsafe fn engine_from<'a>(handle: i64) -> &'a mut AudioEngine {
    unsafe { &mut *(handle as *mut AudioEngine) }
}

// ── audio engine transport ───────────────────────────────────────────────────

#[wasm_bindgen]
pub fn aud_new() -> i64 {
    Box::into_raw(Box::new(AudioEngine::new())) as i64
}

#[wasm_bindgen]
pub fn aud_free(handle: i64) {
    if handle != 0 {
        unsafe { drop(Box::from_raw(handle as *mut AudioEngine)) };
    }
}

#[wasm_bindgen]
pub fn aud_load(handle: i64, bytes: &[u8]) -> f64 {
    let engine = unsafe { engine_from(handle) };
    match engine.load_bytes(bytes) {
        Ok(duration) => duration,
        Err(e) => panic!("aud_load failed: {e}"),
    }
}

// Note: aud_load_path is strictly cfg-gated out of wasm32 in audio_ops.rs.
// We expose a stub here that panics if the Kotlin web target ever accidentally calls it.
#[wasm_bindgen]
pub fn aud_load_path(_handle: i64, _path: String) -> f64 {
    panic!("aud_load_path is not supported on wasm32");
}

#[wasm_bindgen]
pub fn aud_play(handle: i64, from_sec: f64) {
    let engine = unsafe { engine_from(handle) };
    match engine.play(from_sec) {
        Ok(_) => {},
        Err(e) => panic!("aud_play failed: {e}"),
    }
}

#[wasm_bindgen]
pub fn aud_pause(handle: i64) {
    let engine = unsafe { engine_from(handle) };
    engine.pause();
}

#[wasm_bindgen]
pub fn aud_resume(handle: i64) {
    let engine = unsafe { engine_from(handle) };
    engine.resume();
}

#[wasm_bindgen]
pub fn aud_seek_to(handle: i64, sec: f64) {
    let engine = unsafe { engine_from(handle) };
    engine.seek_to(sec);
}

#[wasm_bindgen]
pub fn aud_seek_by(handle: i64, sec: f64) {
    let engine = unsafe { engine_from(handle) };
    engine.seek_by(sec);
}

#[wasm_bindgen]
pub fn aud_set_loop(handle: i64, a_sec: f64, b_sec: f64) {
    let engine = unsafe { engine_from(handle) };
    engine.set_loop(a_sec, b_sec);
}

#[wasm_bindgen]
pub fn aud_clear_loop(handle: i64) {
    let engine = unsafe { engine_from(handle) };
    engine.clear_loop();
}

#[wasm_bindgen]
pub fn aud_position(handle: i64) -> f64 {
    let engine = unsafe { engine_from(handle) };
    engine.position()
}

#[wasm_bindgen]
pub fn aud_state(handle: i64) -> u8 {
    let engine = unsafe { engine_from(handle) };
    engine.state()
}

// Scaffold decode to PCM — matching the JNI/C-ABI shims.
#[wasm_bindgen]
pub fn aud_decode_to_16k_mono_f32(_input_path: String, _out_pcm_path: String) -> i64 {
    -1
}

// ── codec frame extraction ───────────────────────────────────────────────────

#[wasm_bindgen]
pub fn cod_extract_rgba(input_path: String, output_path: String) {
    crate::codec_ops::extract_video_to_rgba(&input_path, &output_path);
}
// ── the metadata calls (src/id3_ops.rs, src/xmp_ops.rs) ───────────────────
//
// The reader's metadata calls, each one function of id3_ops or xmp_ops under its own name. A browser has no paths:
// each takes the file itself, the storage's own open file (a FileSystemSyncAccessHandle), which reads and writes at a
// place without waiting and which the browser gives only to a worker (ffi_worker.js opens the files, and for a write
// the new file `to` that then takes the file's place). `OpfsFile` is that open file as Rust reads, writes and seeks a
// file, as Adobe's XMP SDK takes a file the app opened (XMP_IO: read, write, seek, length). A megabyte is read and
// written at a time; a failure throws an `Error` that carries the function's own words.
struct OpfsFile {
    handle: web_sys::FileSystemSyncAccessHandle,
    at: u64,
}

impl std::io::Read for OpfsFile {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        let options = web_sys::FileSystemReadWriteOptions::new();
        options.set_at(self.at as f64);
        let read = self.handle.read_with_u8_array_and_options(buffer, &options).map_err(|problem| std::io::Error::other(format!("{problem:?}")))? as usize;
        self.at += read as u64;
        Ok(read)
    }
}

impl std::io::Write for OpfsFile {
    fn write(&mut self, buffer: &[u8]) -> std::io::Result<usize> {
        let options = web_sys::FileSystemReadWriteOptions::new();
        options.set_at(self.at as f64);
        let written = self.handle.write_with_u8_array_and_options(buffer, &options).map_err(|problem| std::io::Error::other(format!("{problem:?}")))? as usize;
        self.at += written as u64;
        Ok(written)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.handle.flush().map_err(|problem| std::io::Error::other(format!("{problem:?}")))
    }
}

impl std::io::Seek for OpfsFile {
    fn seek(&mut self, to: std::io::SeekFrom) -> std::io::Result<u64> {
        let place = match to {
            std::io::SeekFrom::Start(place) => place as i64,
            std::io::SeekFrom::End(by) => self.handle.get_size().map_err(|problem| std::io::Error::other(format!("{problem:?}")))? as i64 + by,
            std::io::SeekFrom::Current(by) => self.at as i64 + by,
        };
        if place < 0 {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "a place before the file's start"));
        }
        self.at = place as u64;
        Ok(self.at)
    }
}

#[wasm_bindgen]
pub fn read_id3(file: web_sys::FileSystemSyncAccessHandle) -> Result<String, JsError> {
    crate::id3_ops::id3_from_file(&mut std::io::BufReader::with_capacity(1 << 20, OpfsFile { handle: file, at: 0 })).map_err(|message| JsError::new(&message))
}

#[wasm_bindgen]
pub fn write_id3(file: web_sys::FileSystemSyncAccessHandle, to: web_sys::FileSystemSyncAccessHandle, patch: &str) -> Result<(), JsError> {
    crate::id3_ops::id3_into_file(&mut std::io::BufReader::with_capacity(1 << 20, OpfsFile { handle: file, at: 0 }), &mut std::io::BufWriter::with_capacity(1 << 20, OpfsFile { handle: to, at: 0 }), patch).map_err(|message| JsError::new(&message))
}

#[wasm_bindgen]
pub fn read_xmp(file: web_sys::FileSystemSyncAccessHandle) -> Result<String, JsError> {
    crate::xmp_ops::xmp_from_file(&mut std::io::BufReader::with_capacity(1 << 20, OpfsFile { handle: file, at: 0 })).map_err(|message| JsError::new(&message))
}

#[wasm_bindgen]
pub fn write_xmp(file: web_sys::FileSystemSyncAccessHandle, to: web_sys::FileSystemSyncAccessHandle, namespace: &str, key: &str, value: &str) -> Result<(), JsError> {
    crate::xmp_ops::xmp_into_file(&mut std::io::BufReader::with_capacity(1 << 20, OpfsFile { handle: file, at: 0 }), &mut std::io::BufWriter::with_capacity(1 << 20, OpfsFile { handle: to, at: 0 }), namespace, key, value).map_err(|message| JsError::new(&message))
}

#[wasm_bindgen]
pub fn delete_xmp(file: web_sys::FileSystemSyncAccessHandle, to: web_sys::FileSystemSyncAccessHandle, namespace: &str, key: &str) -> Result<(), JsError> {
    crate::xmp_ops::xmp_out_of_file(&mut std::io::BufReader::with_capacity(1 << 20, OpfsFile { handle: file, at: 0 }), &mut std::io::BufWriter::with_capacity(1 << 20, OpfsFile { handle: to, at: 0 }), namespace, key).map_err(|message| JsError::new(&message))
}

#[wasm_bindgen]
pub fn extract_id3_picture(file: web_sys::FileSystemSyncAccessHandle, to: web_sys::FileSystemSyncAccessHandle, kind: &str) -> Result<(), JsError> {
    crate::id3_ops::picture_from_file(&mut std::io::BufReader::with_capacity(1 << 20, OpfsFile { handle: file, at: 0 }), &mut std::io::BufWriter::with_capacity(1 << 20, OpfsFile { handle: to, at: 0 }), kind).map_err(|message| JsError::new(&message))
}

#[wasm_bindgen]
pub fn extract_id3_object(file: web_sys::FileSystemSyncAccessHandle, to: web_sys::FileSystemSyncAccessHandle, description: &str) -> Result<(), JsError> {
    crate::id3_ops::object_from_file(&mut std::io::BufReader::with_capacity(1 << 20, OpfsFile { handle: file, at: 0 }), &mut std::io::BufWriter::with_capacity(1 << 20, OpfsFile { handle: to, at: 0 }), description).map_err(|message| JsError::new(&message))
}

#[wasm_bindgen]
pub fn embed_id3_picture(file: web_sys::FileSystemSyncAccessHandle, data: web_sys::FileSystemSyncAccessHandle, to: web_sys::FileSystemSyncAccessHandle, mime: &str, kind: &str, description: &str) -> Result<(), JsError> {
    crate::id3_ops::picture_into_file(&mut std::io::BufReader::with_capacity(1 << 20, OpfsFile { handle: file, at: 0 }), &mut OpfsFile { handle: data, at: 0 }, &mut std::io::BufWriter::with_capacity(1 << 20, OpfsFile { handle: to, at: 0 }), mime, kind, description).map_err(|message| JsError::new(&message))
}

#[wasm_bindgen]
pub fn embed_id3_object(file: web_sys::FileSystemSyncAccessHandle, data: web_sys::FileSystemSyncAccessHandle, to: web_sys::FileSystemSyncAccessHandle, mime: &str, file_name: &str, description: &str) -> Result<(), JsError> {
    crate::id3_ops::object_into_file(&mut std::io::BufReader::with_capacity(1 << 20, OpfsFile { handle: file, at: 0 }), &mut OpfsFile { handle: data, at: 0 }, &mut std::io::BufWriter::with_capacity(1 << 20, OpfsFile { handle: to, at: 0 }), mime, file_name, description).map_err(|message| JsError::new(&message))
}
