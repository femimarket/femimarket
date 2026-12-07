//! The ID3 tag of an MP3, through the id3 library: read as JSON, patched, its pictures and objects taken out and put
//! in. Binding-agnostic: a failure is a `String`, and each binding (jni, capi, wasm) turns it into its own failure.

use std::io::Cursor;
use id3::{Content, Frame, Tag, TagLike};
use id3::frame::{
    Comment, EncapsulatedObject, ExtendedLink, ExtendedText, Lyrics, Picture, PictureType,
    SynchronisedLyrics, SynchronisedLyricsType, TimestampFormat,
};

const LANG_ENG: &str = "eng";

// ── THE WHOLE TAG: READ AS JSON, PATCHED, ITS BINARIES TAKEN OUT AND PUT IN ──
//
// These take the tag as the id3 library holds one (`Tag`), never the file: `tag_from_file` reads it out of the file
// and `tag_into_file` writes it back, both through the library's own functions.

/// TagLib's names for the text and link frames (taglib/mpeg/id3v2/id3v2frame.cpp, `frameTranslation`), in lower
/// case. A frame not named here is keyed by its own id.
const FRAME_NAMES: [(&str, &str); 55] = [
    ("TALB", "album"), ("TBPM", "bpm"), ("TCOM", "composer"), ("TCON", "genre"), ("TCOP", "copyright"),
    ("TDEN", "encodingtime"), ("TDLY", "playlistdelay"), ("TDOR", "originaldate"), ("TDRC", "date"),
    ("TDRL", "releasedate"), ("TDTG", "taggingdate"), ("TENC", "encodedby"), ("TEXT", "lyricist"),
    ("TFLT", "filetype"), ("TIT1", "work"), ("TIT2", "title"), ("TIT3", "subtitle"), ("TKEY", "initialkey"),
    ("TLAN", "language"), ("TLEN", "length"), ("TMED", "media"), ("TMOO", "mood"), ("TOAL", "originalalbum"),
    ("TOFN", "originalfilename"), ("TOLY", "originallyricist"), ("TOPE", "originalartist"), ("TOWN", "owner"),
    ("TPE1", "artist"), ("TPE2", "albumartist"), ("TPE3", "conductor"), ("TPE4", "remixer"), ("TPOS", "discnumber"),
    ("TPRO", "producednotice"), ("TPUB", "label"), ("TRCK", "tracknumber"), ("TRSN", "radiostation"),
    ("TRSO", "radiostationowner"), ("TSOA", "albumsort"), ("TSOC", "composersort"), ("TSOP", "artistsort"),
    ("TSOT", "titlesort"), ("TSO2", "albumartistsort"), ("TSRC", "isrc"), ("TSSE", "encoding"),
    ("TSST", "discsubtitle"), ("WCOP", "copyrighturl"), ("WOAF", "filewebpage"), ("WOAR", "artistwebpage"),
    ("WOAS", "audiosourcewebpage"), ("WORS", "radiostationwebpage"), ("WPAY", "paymentwebpage"),
    ("WPUB", "publisherwebpage"), ("TCAT", "podcastcategory"), ("TDES", "podcastdesc"), ("TGID", "podcastid"),
];

/// TagLib's names for the picture types (taglib/toolkit/tpicturetype.h), each with the tag library's own type.
const PICTURE_KINDS: [(&str, PictureType); 21] = [
    ("Other", PictureType::Other), ("FileIcon", PictureType::Icon), ("OtherFileIcon", PictureType::OtherIcon),
    ("FrontCover", PictureType::CoverFront), ("BackCover", PictureType::CoverBack), ("LeafletPage", PictureType::Leaflet),
    ("Media", PictureType::Media), ("LeadArtist", PictureType::LeadArtist), ("Artist", PictureType::Artist),
    ("Conductor", PictureType::Conductor), ("Band", PictureType::Band), ("Composer", PictureType::Composer),
    ("Lyricist", PictureType::Lyricist), ("RecordingLocation", PictureType::RecordingLocation),
    ("DuringRecording", PictureType::DuringRecording), ("DuringPerformance", PictureType::DuringPerformance),
    ("MovieScreenCapture", PictureType::ScreenCapture), ("ColouredFish", PictureType::BrightFish),
    ("Illustration", PictureType::Illustration), ("BandLogo", PictureType::BandLogo), ("PublisherLogo", PictureType::PublisherLogo),
];

/// The tag as JSON text. Every text frame is a key with its text: a named frame under TagLib's name (`title`,
/// `artist`), any other text or link frame under its id (`TYER`), a user text frame (TXXX) under its description,
/// a comment under `comment`, lyrics under `lyrics`, a user link under `url`, synchronised lyrics under
/// `synced_lyrics` as `[time, text]` pairs; the last four take `:<description>` when the frame has one
/// (`lyrics:edited`). A frame with several values, or several frames under one key, give a list. Every binary is one
/// line of `attachments`, by reference: `id` (the frame's id: `APIC` a picture, `GEOB` an object, `PRIV` a private
/// frame), `size_bytes`, and the frame's own details as the tag library holds them: a picture's `kind` (its type by
/// TagLib's name), `description` and `mime`; an object's `file_name`, `description` and `mime`; a private frame's
/// `owner`. A frame that is neither is named in `unsupported`. A tag with no frames is `{"attachments":[]}`.
pub fn tag_to_json(tag: &Tag) -> Result<String, String> {
    let mut out = serde_json::Map::new();
    let mut attachments = Vec::new();
    let mut unsupported = Vec::new();
    for frame in tag.frames() {
        let named = FRAME_NAMES.iter().find(|(id, _)| *id == frame.id()).map(|(_, name)| *name).unwrap_or(frame.id());
        let (key, value) = match frame.content() {
            Content::Text(text) if text.contains('\0') => (named.to_string(), serde_json::Value::Array(text.split('\0').map(|one| serde_json::Value::String(one.to_string())).collect())),
            Content::Text(text) => (named.to_string(), serde_json::Value::String(text.clone())),
            Content::Link(link) => (named.to_string(), serde_json::Value::String(link.clone())),
            Content::ExtendedText(held) => (if held.description.is_empty() { "TXXX".to_string() } else { held.description.clone() }, serde_json::Value::String(held.value.clone())),
            Content::ExtendedLink(held) => (if held.description.is_empty() { "url".to_string() } else { format!("url:{}", held.description) }, serde_json::Value::String(held.link.clone())),
            Content::Comment(held) => (if held.description.is_empty() { "comment".to_string() } else { format!("comment:{}", held.description) }, serde_json::Value::String(held.text.clone())),
            Content::Lyrics(held) => (if held.description.is_empty() { "lyrics".to_string() } else { format!("lyrics:{}", held.description) }, serde_json::Value::String(held.text.clone())),
            Content::SynchronisedLyrics(held) => (if held.description.is_empty() { "synced_lyrics".to_string() } else { format!("synced_lyrics:{}", held.description) }, serde_json::Value::Array(held.content.iter().map(|(at, text)| serde_json::json!([at, text])).collect())),
            Content::Picture(held) => {
                attachments.push(serde_json::json!({ "id": frame.id(), "kind": PICTURE_KINDS.iter().find(|(_, picture_type)| *picture_type == held.picture_type).map(|(name, _)| *name).unwrap_or("Other"), "description": held.description, "mime": held.mime_type, "size_bytes": held.data.len() }));
                continue;
            }
            Content::EncapsulatedObject(held) => {
                attachments.push(serde_json::json!({ "id": frame.id(), "file_name": held.filename, "description": held.description, "mime": held.mime_type, "size_bytes": held.data.len() }));
                continue;
            }
            Content::Private(held) => {
                attachments.push(serde_json::json!({ "id": frame.id(), "owner": held.owner_identifier, "size_bytes": held.private_data.len() }));
                continue;
            }
            Content::Unknown(held) => {
                attachments.push(serde_json::json!({ "id": frame.id(), "size_bytes": held.data.len() }));
                continue;
            }
            _ => {
                unsupported.push(serde_json::Value::String(frame.id().to_string()));
                continue;
            }
        };
        match out.get_mut(&key) {
            None => {
                out.insert(key, value);
            }
            Some(serde_json::Value::Array(held)) if !matches!(frame.content(), Content::SynchronisedLyrics(_)) => held.push(value),
            Some(held) => *held = serde_json::Value::Array(vec![held.take(), value]),
        }
    }
    out.insert("attachments".to_string(), serde_json::Value::Array(attachments));
    if !unsupported.is_empty() {
        out.insert("unsupported".to_string(), serde_json::Value::Array(unsupported));
    }
    serde_json::to_string(&out).map_err(|e| format!("the tag cannot be written as JSON: {e}"))
}

/// `patch` applied to the tag: `patch` is a JSON object whose keys are the ones `tag_to_json` gives. A text sets that frame, a list of texts sets a text frame's several values, a list of `[time, text]` pairs
/// sets synchronised lyrics, `null` removes the frame. A key that names no frame is a user text frame (TXXX) with the
/// key as its description, as TagLib's `setProperties` writes one. Every frame the patch does not name stays as it
/// is, the XMP's with them: a frame is taken out and put in by its key alone, never through the library's `add_frame`,
/// which replaces a frame it holds to be the same one (synchronised lyrics of another description).
pub fn patch_tag(tag: &mut Tag, patch: &str) -> Result<(), String> {
    let patch: serde_json::Map<String, serde_json::Value> = serde_json::from_str(patch).map_err(|e| format!("a patch is a JSON object: {e}"))?;
    for (key, value) in &patch {
        if key == "attachments" || key == "unsupported" {
            return Err(format!("{key} is not patched: a binary is put in with embedId3Picture or embedId3Object"));
        }
        let described = ["comment", "lyrics", "url", "synced_lyrics"].into_iter().find(|word| key == word || key.starts_with(&format!("{word}:")));
        let description = described.map(|word| if key.len() > word.len() { &key[word.len() + 1..] } else { "" }).unwrap_or(if key == "TXXX" { "" } else { key.as_str() });
        let id = FRAME_NAMES.iter().find(|(_, name)| name == key).map(|(id, _)| *id).or(if key.len() == 4 && key != "TXXX" && key != "WXXX" && (key.starts_with('T') || key.starts_with('W')) && key.bytes().all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit()) { Some(key.as_str()) } else { None });
        match (described, id, value) {
            (Some("comment"), _, serde_json::Value::String(_) | serde_json::Value::Null) => {
                let lang = tag.comments().find(|held| held.description == description).map(|held| held.lang.clone()).unwrap_or(LANG_ENG.to_string());
                tag.frames_vec_mut().retain(|frame| !matches!(frame.content(), Content::Comment(held) if held.description == description));
                if let Some(text) = value.as_str() {
                    tag.frames_vec_mut().push(Comment { lang, description: description.to_string(), text: text.to_string() }.into());
                }
            }
            (Some("lyrics"), _, serde_json::Value::String(_) | serde_json::Value::Null) => {
                let lang = tag.lyrics().find(|held| held.description == description).map(|held| held.lang.clone()).unwrap_or(LANG_ENG.to_string());
                tag.frames_vec_mut().retain(|frame| !matches!(frame.content(), Content::Lyrics(held) if held.description == description));
                if let Some(text) = value.as_str() {
                    tag.frames_vec_mut().push(Lyrics { lang, description: description.to_string(), text: text.to_string() }.into());
                }
            }
            (Some("url"), _, serde_json::Value::String(_) | serde_json::Value::Null) => {
                tag.frames_vec_mut().retain(|frame| !matches!(frame.content(), Content::ExtendedLink(held) if held.description == description));
                if let Some(link) = value.as_str() {
                    tag.frames_vec_mut().push(ExtendedLink { description: description.to_string(), link: link.to_string() }.into());
                }
            }
            (Some("synced_lyrics"), _, serde_json::Value::Array(_) | serde_json::Value::Null) => {
                let old = tag.synchronised_lyrics().find(|held| held.description == description).map(|held| (held.lang.clone(), held.timestamp_format, held.content_type)).unwrap_or((LANG_ENG.to_string(), TimestampFormat::Ms, SynchronisedLyricsType::Lyrics));
                tag.frames_vec_mut().retain(|frame| !matches!(frame.content(), Content::SynchronisedLyrics(held) if held.description == description));
                if let Some(pairs) = value.as_array() {
                    let mut content = Vec::with_capacity(pairs.len());
                    for pair in pairs {
                        content.push((
                            pair.get(0).and_then(|at| at.as_u64()).ok_or(format!("{key} takes [time, text] pairs"))? as u32,
                            pair.get(1).and_then(|text| text.as_str()).ok_or(format!("{key} takes [time, text] pairs"))?.to_string(),
                        ));
                    }
                    tag.frames_vec_mut().push(SynchronisedLyrics { lang: old.0, timestamp_format: old.1, content_type: old.2, description: description.to_string(), content }.into());
                }
            }
            (None, Some(id), serde_json::Value::Null) => {
                tag.remove(id);
            }
            (None, Some(id), serde_json::Value::String(text)) if id.starts_with('W') => {
                tag.remove(id);
                tag.frames_vec_mut().push(Frame::link(id, text.as_str()));
            }
            (None, Some(id), serde_json::Value::String(text)) => tag.set_text(id, text.as_str()),
            (None, Some(id), serde_json::Value::Array(texts)) if id.starts_with('T') && texts.iter().all(|text| text.is_string()) => tag.set_text_values(id, texts.iter().map(|text| text.as_str().unwrap_or(""))),
            (None, None, serde_json::Value::String(_) | serde_json::Value::Null) => {
                tag.remove_extended_text(Some(description), None);
                if let Some(text) = value.as_str() {
                    tag.frames_vec_mut().push(ExtendedText { description: description.to_string(), value: text.to_string() }.into());
                }
            }
            _ => return Err(format!("{key} does not take {value}")),
        }
    }
    Ok(())
}

// ── THE FOUR ID3 CALLS, THROUGH THE FILE ITSELF ──────────────────────────────
//
// As xmp_ops's file functions take a file: these take the open file, never bytes the caller read out of it. What kind
// of file it is comes from `infer`; the tag is read, skipped and written by the id3 library's own functions
// (`Tag::read_from2`, `Tag::skip`, `Tag::write_to`). Only the tag is read into memory; a
// write puts the new tag in `out` and copies the audio after it a piece at a time.

/// The ID3 tag of the open file: a tag with no frames when it is MP3 audio with no tag before it, none when the file
/// is not an MP3.
pub fn tag_from_file<R: std::io::Read + std::io::Seek>(file: &mut R) -> Result<Option<Tag>, String> {
    let mut head = [0u8; 12];
    let held = file.read(&mut head).map_err(|e| format!("the file cannot be read: {e}"))?;
    file.rewind().map_err(|e| format!("the file cannot be read: {e}"))?;
    if infer::get(&head[..held]).map(|kind| kind.mime_type()) != Some("audio/mpeg") {
        return Ok(None);
    }
    match Tag::read_from2(&mut *file) {
        Ok(tag) => Ok(Some(tag)),
        Err(id3::Error { kind: id3::ErrorKind::NoTag, .. }) => Ok(Some(Tag::new())),
        Err(e) => Err(format!("the ID3 tag cannot be read: {e}")),
    }
}

/// The open MP3 written to `out` with `tag` in place of the tag it holds; the audio stays as it is.
pub fn tag_into_file<R: std::io::Read + std::io::Seek, W: std::io::Write>(tag: &Tag, file: &mut R, out: &mut W) -> Result<(), String> {
    let mut bytes = Vec::new();
    tag.write_to(&mut bytes, tag.version()).map_err(|e| format!("the ID3 tag cannot be written: {e}"))?;
    // The tag library, reading a tag, keeps one picture of a type, one synchronised lyrics of a language and kind and
    // one object of a description: a write after which it would read fewer frames than were written is refused.
    if Tag::read_from2(Cursor::new(&bytes)).map_err(|e| format!("the ID3 tag cannot be read back: {e}"))?.frames().count() != tag.frames().count() {
        return Err("this write would lose a frame: the tag library keeps one picture of a type, one synchronised lyrics of a language and kind, and one object of a description".to_string());
    }
    out.write_all(&bytes).map_err(|e| format!("the new file cannot be written: {e}"))?;
    file.rewind().map_err(|e| format!("the file cannot be read: {e}"))?;
    if !Tag::skip(&mut *file).map_err(|e| format!("the ID3 tag cannot be read: {e}"))? {
        file.rewind().map_err(|e| format!("the file cannot be read: {e}"))?;
    }
    std::io::copy(file, out).map_err(|e| format!("the audio cannot be copied: {e}"))?;
    out.flush().map_err(|e| format!("the new file cannot be written: {e}"))
}

/// The open MP3's ID3 tag as the JSON text `tag_to_json` gives.
pub fn id3_from_file<R: std::io::Read + std::io::Seek>(file: &mut R) -> Result<String, String> {
    tag_to_json(&tag_from_file(file)?.ok_or("the file is not an MP3: only an MP3's ID3 tag is read and written")?)
}

/// The open MP3 written to `out` with `patch` applied to its tag as `patch_tag` applies one; the audio stays as it is.
pub fn id3_into_file<R: std::io::Read + std::io::Seek, W: std::io::Write>(file: &mut R, out: &mut W, patch: &str) -> Result<(), String> {
    let mut tag = tag_from_file(file)?.ok_or("the file is not an MP3: only an MP3's ID3 tag is read and written")?;
    patch_tag(&mut tag, patch)?;
    tag_into_file(&tag, file, out)
}

/// The picture of the type `kind` names (TagLib's name, as `tag_to_json` lists it) in the open MP3's tag, written to
/// `out`. The tag library holds one picture of a type.
pub fn picture_from_file<R: std::io::Read + std::io::Seek, W: std::io::Write>(file: &mut R, out: &mut W, kind: &str) -> Result<(), String> {
    let tag = tag_from_file(file)?.ok_or("the file is not an MP3: only an MP3's ID3 tag is read and written")?;
    let picture_type = PICTURE_KINDS.iter().find(|(name, _)| *name == kind).map(|(_, picture_type)| *picture_type).ok_or(format!("{kind} is not a picture's kind: one is {}", PICTURE_KINDS.map(|(name, _)| name).join(", ")))?;
    out.write_all(&tag.pictures().find(|picture| picture.picture_type == picture_type).ok_or(format!("the tag has no picture of the kind {kind}"))?.data).map_err(|e| format!("the new file cannot be written: {e}"))?;
    out.flush().map_err(|e| format!("the new file cannot be written: {e}"))
}

/// The object with the description `description` in the open MP3's tag, written to `out`. The tag library holds one
/// object of a description.
pub fn object_from_file<R: std::io::Read + std::io::Seek, W: std::io::Write>(file: &mut R, out: &mut W, description: &str) -> Result<(), String> {
    let tag = tag_from_file(file)?.ok_or("the file is not an MP3: only an MP3's ID3 tag is read and written")?;
    out.write_all(&tag.encapsulated_objects().find(|held| held.description == description).ok_or(format!("the tag has no object with the description {description}"))?.data).map_err(|e| format!("the new file cannot be written: {e}"))?;
    out.flush().map_err(|e| format!("the new file cannot be written: {e}"))
}

/// The open MP3 written to `out` with the open file `data` put into its tag as a picture: `mime` its type, `kind` the
/// picture's type by TagLib's name (`LeadArtist`, as `tag_to_json` lists it), `description` its description. The tag
/// library keeps one picture of a type (`TagLike::add_frame`): a picture of that type that is there is replaced. The
/// audio stays as it is.
pub fn picture_into_file<R: std::io::Read + std::io::Seek, D: std::io::Read, W: std::io::Write>(file: &mut R, data: &mut D, out: &mut W, mime: &str, kind: &str, description: &str) -> Result<(), String> {
    let mut tag = tag_from_file(file)?.ok_or("the file is not an MP3: only an MP3's ID3 tag is read and written")?;
    let picture_type = PICTURE_KINDS.iter().find(|(name, _)| *name == kind).map(|(_, picture_type)| *picture_type).ok_or(format!("{kind} is not a picture's kind: one is {}", PICTURE_KINDS.map(|(name, _)| name).join(", ")))?;
    let mut held = Vec::new();
    data.read_to_end(&mut held).map_err(|e| format!("the file to put in cannot be read: {e}"))?;
    tag.add_frame(Picture { mime_type: mime.to_string(), picture_type, description: description.to_string(), data: held });
    tag_into_file(&tag, file, out)
}

/// The open MP3 written to `out` with the open file `data` put into its tag as an object: `mime` its type, `file_name`
/// its file name, `description` its description. The tag library keeps one object of a description
/// (`TagLike::add_frame`): an object of that description that is there is replaced. The audio stays as it is.
pub fn object_into_file<R: std::io::Read + std::io::Seek, D: std::io::Read, W: std::io::Write>(file: &mut R, data: &mut D, out: &mut W, mime: &str, file_name: &str, description: &str) -> Result<(), String> {
    let mut tag = tag_from_file(file)?.ok_or("the file is not an MP3: only an MP3's ID3 tag is read and written")?;
    let mut held = Vec::new();
    data.read_to_end(&mut held).map_err(|e| format!("the file to put in cannot be read: {e}"))?;
    tag.add_frame(EncapsulatedObject { mime_type: mime.to_string(), filename: file_name.to_string(), description: description.to_string(), data: held });
    tag_into_file(&tag, file, out)
}

// The calls as a phone or a desktop makes them, by the file's path: Rust opens the file itself. A write goes to
// `<path>.new` and that is renamed over the file in one step, as ExifTool writes a file ("renaming a temporary file to
// replace the original"): a write that fails or stops half way leaves the file as it was. A browser has no paths: there
// the worker opens the files and hands them to the same file functions above (src/wasm.rs).

/// readId3: the ID3 tag of the MP3 at `path`, as JSON text.
#[cfg(not(target_arch = "wasm32"))]
pub fn read_id3(path: &str) -> Result<String, String> {
    id3_from_file(&mut std::io::BufReader::new(std::fs::File::open(path).map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { format!("this device keeps no file {path}") } else { format!("the file cannot be opened: {e}") })?))
}

/// writeId3: the JSON object `patch` applied to the tag of the MP3 at `path`.
#[cfg(not(target_arch = "wasm32"))]
pub fn write_id3(path: &str, patch: &str) -> Result<(), String> {
    let file = std::fs::File::open(path).map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { format!("this device keeps no file {path}") } else { format!("the file cannot be opened: {e}") })?;
    let new = format!("{path}.new");
    let done = std::fs::File::create(&new).map_err(|e| format!("the new file cannot be made: {e}")).and_then(|out| id3_into_file(&mut std::io::BufReader::new(file), &mut std::io::BufWriter::new(out), patch)).and_then(|()| std::fs::rename(&new, path).map_err(|e| format!("the new file cannot take the file's place: {e}")));
    if done.is_err() {
        let _ = std::fs::remove_file(&new);
    }
    done
}

/// extractId3Picture: the picture of the type `kind` names in the tag of the MP3 at `path`, written as the file at
/// `out_path`.
#[cfg(not(target_arch = "wasm32"))]
pub fn extract_id3_picture(path: &str, kind: &str, out_path: &str) -> Result<(), String> {
    let file = std::fs::File::open(path).map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { format!("this device keeps no file {path}") } else { format!("the file cannot be opened: {e}") })?;
    let new = format!("{out_path}.new");
    let done = std::fs::File::create(&new).map_err(|e| format!("the new file cannot be made: {e}")).and_then(|out| picture_from_file(&mut std::io::BufReader::new(file), &mut std::io::BufWriter::new(out), kind)).and_then(|()| std::fs::rename(&new, out_path).map_err(|e| format!("the new file cannot take the file's place: {e}")));
    if done.is_err() {
        let _ = std::fs::remove_file(&new);
    }
    done
}

/// extractId3Object: the object with the description `description` in the tag of the MP3 at `path`, written as the
/// file at `out_path`.
#[cfg(not(target_arch = "wasm32"))]
pub fn extract_id3_object(path: &str, description: &str, out_path: &str) -> Result<(), String> {
    let file = std::fs::File::open(path).map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { format!("this device keeps no file {path}") } else { format!("the file cannot be opened: {e}") })?;
    let new = format!("{out_path}.new");
    let done = std::fs::File::create(&new).map_err(|e| format!("the new file cannot be made: {e}")).and_then(|out| object_from_file(&mut std::io::BufReader::new(file), &mut std::io::BufWriter::new(out), description)).and_then(|()| std::fs::rename(&new, out_path).map_err(|e| format!("the new file cannot take the file's place: {e}")));
    if done.is_err() {
        let _ = std::fs::remove_file(&new);
    }
    done
}

/// embedId3Picture: the file at `in_path` put into the tag of the MP3 at `path` as a picture, as `picture_into_file`
/// puts one in.
#[cfg(not(target_arch = "wasm32"))]
pub fn embed_id3_picture(path: &str, in_path: &str, mime: &str, kind: &str, description: &str) -> Result<(), String> {
    let file = std::fs::File::open(path).map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { format!("this device keeps no file {path}") } else { format!("the file cannot be opened: {e}") })?;
    let mut data = std::fs::File::open(in_path).map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { format!("this device keeps no file {in_path}") } else { format!("the file cannot be opened: {e}") })?;
    let new = format!("{path}.new");
    let done = std::fs::File::create(&new).map_err(|e| format!("the new file cannot be made: {e}")).and_then(|out| picture_into_file(&mut std::io::BufReader::new(file), &mut data, &mut std::io::BufWriter::new(out), mime, kind, description)).and_then(|()| std::fs::rename(&new, path).map_err(|e| format!("the new file cannot take the file's place: {e}")));
    if done.is_err() {
        let _ = std::fs::remove_file(&new);
    }
    done
}

/// embedId3Object: the file at `in_path` put into the tag of the MP3 at `path` as an object, as `object_into_file`
/// puts one in.
#[cfg(not(target_arch = "wasm32"))]
pub fn embed_id3_object(path: &str, in_path: &str, mime: &str, file_name: &str, description: &str) -> Result<(), String> {
    let file = std::fs::File::open(path).map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { format!("this device keeps no file {path}") } else { format!("the file cannot be opened: {e}") })?;
    let mut data = std::fs::File::open(in_path).map_err(|e| if e.kind() == std::io::ErrorKind::NotFound { format!("this device keeps no file {in_path}") } else { format!("the file cannot be opened: {e}") })?;
    let new = format!("{path}.new");
    let done = std::fs::File::create(&new).map_err(|e| format!("the new file cannot be made: {e}")).and_then(|out| object_into_file(&mut std::io::BufReader::new(file), &mut data, &mut std::io::BufWriter::new(out), mime, file_name, description)).and_then(|()| std::fs::rename(&new, path).map_err(|e| format!("the new file cannot take the file's place: {e}")));
    if done.is_err() {
        let _ = std::fs::remove_file(&new);
    }
    done
}
