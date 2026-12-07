package market.femi.ui

// The metadata calls. Each is one function of the Rust FFI under its own name (ffi/src/id3_ops.rs and
// ffi/src/xmp_ops.rs): this side says which file, and Rust opens it and does all the work. Rust reads only the part of
// the file that holds the metadata. A write puts the file with its new metadata, a piece at a time, into `<file>.new`
// and renames that over the file in one step, as ExifTool writes a file ("renaming a temporary file to replace the
// original"): a write that fails or stops half way leaves the file as it was. A failure throws with the function's own
// words.

/** id3.read: the ID3 tag of the MP3 this device keeps under `file`, as JSON text. Text is given whole; a binary is
 *  listed in `attachments` by reference, its bytes left in the file: `id` (`APIC` a picture, `GEOB` an object, `PRIV`
 *  a private frame), `size_bytes`, and its own details (a picture's `kind`, `description` and `mime`; an object's
 *  `file_name`, `description` and `mime`; a private frame's `owner`). */
expect suspend fun readId3(file: String): String

/** id3.write: the JSON object `patch` applied to the file's ID3 tag. A key with a text sets that frame, a key with
 *  null removes it, and every frame the patch does not name stays as it is, the XMP with them. */
expect suspend fun writeId3(file: String, patch: String)

/** xmp.read: the XMP the file holds, as XML text; "" when it holds none. The file is an MP3, MP4, MOV, JPEG, PNG, WAV
 *  or another kind that holds XMP. */
expect suspend fun readXmp(file: String): String

/** xmp.write: the XMP property `key` of the schema `namespace` set to `value` in the file; `key` may carry the
 *  schema's prefix (`xmpDM:genre`). Every other property, and everything else in the file, stays as it is. */
expect suspend fun writeXmp(file: String, namespace: String, key: String, value: String)

/** xmp.delete: the XMP property `key` of the schema `namespace` taken out of the file; `key` may name one item of a
 *  list (`subject[2]`): the items after it move up one place. Every other property, and everything else in the
 *  file, stays as it is. */
expect suspend fun deleteXmp(file: String, namespace: String, key: String)

/** id3.extract_picture: the picture of the kind `kind` (as id3.read lists it: `FrontCover`, `LeadArtist`) in the MP3's
 *  ID3 tag, written as the file this device keeps under `outPath`. */
expect suspend fun extractId3Picture(file: String, kind: String, outPath: String)

/** id3.extract_object: the object with the description `description` in the MP3's ID3 tag, written as the file this
 *  device keeps under `outPath`. */
expect suspend fun extractId3Object(file: String, description: String, outPath: String)

/** id3.embed_picture: the file this device keeps under `inPath` put into the MP3's ID3 tag as a picture: `mime` its
 *  type, `kind` the picture's type by TagLib's name (`FrontCover`, `LeadArtist`, as id3.read lists it), `description`
 *  its description. The tag keeps one picture of a kind: one of that kind that is there is replaced. */
expect suspend fun embedId3Picture(file: String, inPath: String, mime: String, kind: String, description: String)

/** id3.embed_object: the file this device keeps under `inPath` put into the MP3's ID3 tag as an object: `mime` its
 *  type, `fileName` its file name, `description` its description. The tag keeps one object of a description: one of
 *  that description that is there is replaced. */
expect suspend fun embedId3Object(file: String, inPath: String, mime: String, fileName: String, description: String)
