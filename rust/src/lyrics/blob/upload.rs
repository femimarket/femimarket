use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Upload64 {
    /// This row's own id: its place in the table, from 1, given when it is written and never changed.
    pub id: u64, // Offset 0..8   (8 bytes)
    /// The file's size in bytes.
    pub size: u64, // Offset 8..16  (8 bytes)
    /// When a piece last arrived, in seconds since 1970.
    pub changed: u64, // Offset 16..24 (8 bytes)
    /// The writing the file belongs to: row n of the writing table.
    pub writing: u64, // Offset 24..32 (8 bytes)
    /// Unused.
    pub _pad: [u8; 32], // Offset 32..64 (32 bytes)
}

/// One uploaded file: its bytes are files/{name} in the lyrics data folder, written a piece at a time, in any order.
/// The name is the one the device keeps the file under, so it is the same in both places; the name the user's file
/// had is kept as data and never used as a path (OWASP file upload: the application makes the stored name).
#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Upload {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Upload64, // Offset 0..64     (64 bytes)
    /// This row's own id: its place in the table, from 1, given when it is written and never changed.
    pub id: u64, // Offset 64..72    (8 bytes)
    /// The file's size in bytes, given with its first piece and the same with every piece after.
    pub size: u64, // Offset 72..80    (8 bytes)
    /// When a piece last arrived, in seconds since 1970.
    pub changed: u64, // Offset 80..88    (8 bytes)
    /// One byte per piece of PIECE_BYTES, 1 once that piece has arrived: 1024 pieces, so a file of 1 GiB at most.
    pub have: [u8; 1024], // Offset 88..1112  (1024 bytes)
    /// The writing the file belongs to: row n of the writing table.
    pub writing: u64, // Offset 1112..1120 (8 bytes)
    /// Unused.
    pub _pad_2: [u8; 8], // Offset 1120..1128 (8 bytes)
    /// The name the file is kept under, here and on the device: a UUID the device made, a dot and the file's own
    /// ending, "3f9c2e1a-7b4d-4c8e-9a1f-5d2e8b6c0a47.mp3", zero padded.
    pub name: [u8; 48], // Offset 1128..1176 (48 bytes)
    /// The name the user's file had when it was picked, zero padded, cut where a letter ends when it does not fit.
    pub original: [u8; 128], // Offset 1176..1304 (128 bytes)
}

impl Row for Upload {
    type First64 = Upload64;

    /// Zeroes the first 64 bytes, then copies the id, writing, size and changed into them, verbatim.
    fn materialise(&mut self) {
        self._64 = Upload64::new_zeroed();
        self._64.id = self.id;
        self._64.writing = self.writing;
        self._64.size = self.size;
        self._64.changed = self.changed;
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::size_of::<Upload64>() == 64);
const _: () = assert!(std::mem::size_of::<Upload>() == 1304);
const _: () = assert!(std::mem::offset_of!(Upload, _64) == 0);
const _: () = assert!(std::mem::offset_of!(Upload, have) == 88);
const _: () = assert!(std::mem::offset_of!(Upload, writing) == 1112);
const _: () = assert!(std::mem::offset_of!(Upload, name) == 1128);
const _: () = assert!(std::mem::offset_of!(Upload, original) == 1176);

impl Stored for Upload {
    const FILE: &'static str = "upload";
    const FRESH: bool = false;
    type Needs<'a> = ();

    fn after_open(_rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        Ok(())
    }
}
