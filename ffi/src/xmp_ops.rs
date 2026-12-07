//! The XMP packet of a file, through `xmpkit`: read as the XML text it is stored as, and one property set or deleted at a time.
//! Binding-agnostic: a failure is a `String`, and each binding (jni, capi, wasm) turns it into its own failure.

use xmpkit::XmpValue;

// ── THE XMP OF AN MP3, READ AS IT IS AND SET ONE PROPERTY AT A TIME ──────────
//
// In an MP3 the XMP packet is the data of the ID3v2 private frame (PRIV) whose owner is "XMP". These take the tag as
// the id3 library holds one, as id3_ops's tag functions do, never the file.

/// The XMP packet the tag holds, as the XML text it is stored as; "" when the tag holds none.
pub fn xmp_from_tag(tag: &id3::Tag) -> Result<String, String> {
    match tag.frames().find_map(|frame| match frame.content() {
        id3::Content::Private(held) if held.owner_identifier == "XMP" => Some(&held.private_data),
        _ => None,
    }) {
        Some(packet) => String::from_utf8(packet.clone()).map_err(|_| "the XMP is not utf-8".to_string()),
        None => Ok(String::new()),
    }
}

/// The XMP property `key` of `namespace` set to `value` in the tag: the packet the tag holds is read, the one property set, and the packet put back as the tag's one XMP frame; every other frame stays as it is.
/// With no packet a new one is made. `namespace` is the schema's address; `key` may carry the schema's prefix
/// (`xmpDM:genre`), and a schema this library does not know is registered under that prefix first.
pub fn xmp_into_tag(tag: &mut id3::Tag, namespace: &str, key: &str, value: &str) -> Result<(), String> {
    use id3::TagLike;
    let mut meta = match tag.frames().find_map(|frame| match frame.content() {
        id3::Content::Private(held) if held.owner_identifier == "XMP" => Some(&held.private_data),
        _ => None,
    }) {
        Some(packet) => xmpkit::XmpMeta::parse(std::str::from_utf8(packet).map_err(|_| "the XMP is not utf-8".to_string())?).map_err(|e| format!("the XMP cannot be read: {e}"))?,
        None => xmpkit::XmpMeta::new(),
    };
    if let Some((prefix, _)) = key.split_once(':') {
        xmpkit::register_namespace(namespace, prefix).map_err(|e| format!("the XMP schema cannot be registered: {e}"))?;
    }
    meta.set_property(namespace, key.split_once(':').map(|(_, name)| name).unwrap_or(key), XmpValue::String(value.to_string())).map_err(|e| format!("the XMP property cannot be set: {e}"))?;
    let packet = meta.serialize_packet().map_err(|e| format!("the XMP cannot be written: {e}"))?;
    tag.frames_vec_mut().retain(|frame| !matches!(frame.content(), id3::Content::Private(held) if held.owner_identifier == "XMP"));
    tag.frames_vec_mut().push(id3::Frame::with_content("PRIV", id3::Content::Private(id3::frame::Private { owner_identifier: "XMP".to_string(), private_data: packet.into_bytes() })));
    Ok(())
}

/// The XMP property `key` of `namespace` taken out of the tag: the packet the tag holds is read, the one property (or
/// the one item of a list, `subject[2]`) deleted, and the packet put back as the tag's one XMP frame; every other
/// frame stays as it is. With no packet nothing changes. `namespace` and `key` are as `xmp_into_tag` takes them.
pub fn xmp_out_of_tag(tag: &mut id3::Tag, namespace: &str, key: &str) -> Result<(), String> {
    use id3::TagLike;
    let mut meta = match tag.frames().find_map(|frame| match frame.content() {
        id3::Content::Private(held) if held.owner_identifier == "XMP" => Some(&held.private_data),
        _ => None,
    }) {
        Some(packet) => xmpkit::XmpMeta::parse(std::str::from_utf8(packet).map_err(|_| "the XMP is not utf-8".to_string())?).map_err(|e| format!("the XMP cannot be read: {e}"))?,
        None => return Ok(()),
    };
    if let Some((prefix, _)) = key.split_once(':') {
        xmpkit::register_namespace(namespace, prefix).map_err(|e| format!("the XMP schema cannot be registered: {e}"))?;
    }
    meta.delete_property(namespace, key.split_once(':').map(|(_, name)| name).unwrap_or(key)).map_err(|e| format!("the XMP property cannot be deleted: {e}"))?;
    let packet = meta.serialize_packet().map_err(|e| format!("the XMP cannot be written: {e}"))?;
    tag.frames_vec_mut().retain(|frame| !matches!(frame.content(), id3::Content::Private(held) if held.owner_identifier == "XMP"));
    tag.frames_vec_mut().push(id3::Frame::with_content("PRIV", id3::Content::Private(id3::frame::Private { owner_identifier: "XMP".to_string(), private_data: packet.into_bytes() })));
    Ok(())
}

// ── THE XMP OF ANY FILE, READ AND SET THROUGH THE FILE ITSELF ────────────────
//
// As Adobe's XMP SDK takes a file (XMP_IO: read, seek, length, write, and a temp file that replaces the original):
// these take the open file, never its bytes. Only the part that holds the XMP is read into memory; a write copies the
// rest of the file to `out` a piece at a time. An MP3 (as `infer` names the file's kind) goes through the id3 library
// and the two tag functions above, so every ID3 frame stays as it is: xmpkit's own MP3 writer takes every private
// frame for the XMP's and drops it. Every other kind goes through xmpkit's handler for that kind (MP4, MOV, JPEG, PNG,
// WAV, …).

/// The XMP the file holds, as XML text; "" when it holds none. An MP3's is the packet as it is stored; any other
/// kind's is the packet as xmpkit writes what it read (only the XMP, nothing taken from the file's other metadata).
pub fn xmp_from_file<R: std::io::Read + std::io::Seek>(file: &mut R) -> Result<String, String> {
    use xmpkit::files::handler::FileHandler;
    if let Some(tag) = crate::id3_ops::tag_from_file(file)? {
        return xmp_from_tag(&tag);
    }
    let registry = xmpkit::files::registry::default_registry();
    let handler = registry.find_by_detection(file).map_err(|e| format!("the file cannot be read: {e}"))?.ok_or_else(|| "this kind of file holds no XMP: an MP3, MP4, MOV, JPEG, PNG, GIF, TIFF, WebP, WAV, AVI, PSD, PDF or SVG does".to_string())?;
    file.rewind().map_err(|e| format!("the file cannot be read: {e}"))?;
    match handler.read_xmp(file, &xmpkit::XmpOptions::default().only_xmp()).map_err(|e| format!("the XMP cannot be read: {e}"))? {
        Some(meta) => meta.serialize_packet().map_err(|e| format!("the XMP cannot be written as text: {e}")),
        None => Ok(String::new()),
    }
}

/// The file written to `out` with the XMP property `key` of `namespace` set to `value`: the XMP the file holds is
/// read, the one property set, and the file copied to `out` with the new XMP in place of the old; everything else in
/// the file stays as it is. With no XMP a new packet is made. `namespace` and `key` are as `xmp_into_tag` takes them.
pub fn xmp_into_file<R: std::io::Read + std::io::Seek, W: std::io::Write + std::io::Seek>(file: &mut R, out: &mut W, namespace: &str, key: &str, value: &str) -> Result<(), String> {
    use xmpkit::files::handler::FileHandler;
    if let Some(mut tag) = crate::id3_ops::tag_from_file(file)? {
        xmp_into_tag(&mut tag, namespace, key, value)?;
        return crate::id3_ops::tag_into_file(&tag, file, out);
    }
    let registry = xmpkit::files::registry::default_registry();
    let handler = registry.find_by_detection(file).map_err(|e| format!("the file cannot be read: {e}"))?.ok_or_else(|| "this kind of file holds no XMP: an MP3, MP4, MOV, JPEG, PNG, GIF, TIFF, WebP, WAV, AVI, PSD, PDF or SVG does".to_string())?;
    file.rewind().map_err(|e| format!("the file cannot be read: {e}"))?;
    let mut meta = handler.read_xmp(file, &xmpkit::XmpOptions::default().only_xmp()).map_err(|e| format!("the XMP cannot be read: {e}"))?.unwrap_or_else(xmpkit::XmpMeta::new);
    if let Some((prefix, _)) = key.split_once(':') {
        xmpkit::register_namespace(namespace, prefix).map_err(|e| format!("the XMP schema cannot be registered: {e}"))?;
    }
    meta.set_property(namespace, key.split_once(':').map(|(_, name)| name).unwrap_or(key), XmpValue::String(value.to_string())).map_err(|e| format!("the XMP property cannot be set: {e}"))?;
    file.rewind().map_err(|e| format!("the file cannot be read: {e}"))?;
    handler.write_xmp(file, out, &meta).map_err(|e| format!("the XMP cannot be written: {e}"))?;
    out.flush().map_err(|e| format!("the new file cannot be written: {e}"))
}

/// The file written to `out` with the XMP property `key` of `namespace` taken out: the XMP the file holds is read,
/// the one property (or the one item of a list, `subject[2]`) deleted, and the file copied to `out` with the new XMP
/// in place of the old; everything else in the file stays as it is. `namespace` and `key` are as `xmp_into_tag`
/// takes them.
pub fn xmp_out_of_file<R: std::io::Read + std::io::Seek, W: std::io::Write + std::io::Seek>(file: &mut R, out: &mut W, namespace: &str, key: &str) -> Result<(), String> {
    use xmpkit::files::handler::FileHandler;
    if let Some(mut tag) = crate::id3_ops::tag_from_file(file)? {
        xmp_out_of_tag(&mut tag, namespace, key)?;
        return crate::id3_ops::tag_into_file(&tag, file, out);
    }
    let registry = xmpkit::files::registry::default_registry();
    let handler = registry.find_by_detection(file).map_err(|e| format!("the file cannot be read: {e}"))?.ok_or_else(|| "this kind of file holds no XMP: an MP3, MP4, MOV, JPEG, PNG, GIF, TIFF, WebP, WAV, AVI, PSD, PDF or SVG does".to_string())?;
    file.rewind().map_err(|e| format!("the file cannot be read: {e}"))?;
    let mut meta = handler.read_xmp(file, &xmpkit::XmpOptions::default().only_xmp()).map_err(|e| format!("the XMP cannot be read: {e}"))?.unwrap_or_else(xmpkit::XmpMeta::new);
    if let Some((prefix, _)) = key.split_once(':') {
        xmpkit::register_namespace(namespace, prefix).map_err(|e| format!("the XMP schema cannot be registered: {e}"))?;
    }
    meta.delete_property(namespace, key.split_once(':').map(|(_, name)| name).unwrap_or(key)).map_err(|e| format!("the XMP property cannot be deleted: {e}"))?;
    file.rewind().map_err(|e| format!("the file cannot be read: {e}"))?;
    handler.write_xmp(file, out, &meta).map_err(|e| format!("the XMP cannot be written: {e}"))?;
    out.flush().map_err(|e| format!("the new file cannot be written: {e}"))
}

// The three XMP calls as a phone or a desktop makes them, by the file's path, as id3_ops's four: Rust opens the file
// itself, and a write or a delete goes to `<path>.new`, renamed over the file in one step. A browser has no paths:
// there the worker opens the files and hands them to the three file functions above (src/wasm.rs).

/// readXmp: the XMP the file at `path` holds, as XML text; "" when it holds none.
#[cfg(not(target_arch = "wasm32"))]
pub fn read_xmp(path: &str) -> Result<String, String> {
    xmp_from_file(&mut std::io::BufReader::new(std::fs::File::open(path).map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { format!("this device keeps no file {path}") } else { format!("the file cannot be opened: {e}") })?))
}

/// writeXmp: the XMP property `key` of the schema `namespace` set to `value` in the file at `path`.
#[cfg(not(target_arch = "wasm32"))]
pub fn write_xmp(path: &str, namespace: &str, key: &str, value: &str) -> Result<(), String> {
    let file = std::fs::File::open(path).map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { format!("this device keeps no file {path}") } else { format!("the file cannot be opened: {e}") })?;
    let new = format!("{path}.new");
    let done = std::fs::File::create(&new).map_err(|e| format!("the new file cannot be made: {e}")).and_then(|out| xmp_into_file(&mut std::io::BufReader::new(file), &mut std::io::BufWriter::new(out), namespace, key, value)).and_then(|()| std::fs::rename(&new, path).map_err(|e| format!("the new file cannot take the file's place: {e}")));
    if done.is_err() {
        let _ = std::fs::remove_file(&new);
    }
    done
}

/// deleteXmp: the XMP property `key` of the schema `namespace` taken out of the file at `path`.
#[cfg(not(target_arch = "wasm32"))]
pub fn delete_xmp(path: &str, namespace: &str, key: &str) -> Result<(), String> {
    let file = std::fs::File::open(path).map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { format!("this device keeps no file {path}") } else { format!("the file cannot be opened: {e}") })?;
    let new = format!("{path}.new");
    let done = std::fs::File::create(&new).map_err(|e| format!("the new file cannot be made: {e}")).and_then(|out| xmp_out_of_file(&mut std::io::BufReader::new(file), &mut std::io::BufWriter::new(out), namespace, key)).and_then(|()| std::fs::rename(&new, path).map_err(|e| format!("the new file cannot take the file's place: {e}")));
    if done.is_err() {
        let _ = std::fs::remove_file(&new);
    }
    done
}
