use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};
use crate::stories::blob::storyboard::NodeId;

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Asset64 {
    /// Copy of the Asset's `id`.
    pub id: NodeId, // Offset 0..16 (16 bytes)
    /// Copy of the Asset's `name`.
    pub name: [u8; 48], // Offset 16..64 (48 bytes)
}

/// One media file, whichever kind it is. Its bytes are files/{name} in the stories data folder. A Storyboard points
/// at it by `id` (an `AudioTrack`'s `asset_id`).
#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Asset {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Asset64, // Offset 0..64 (64 bytes)
    /// This asset's id.
    pub id: NodeId, // Offset 64..80 (16 bytes)
    /// The name the file is kept under in the files folder, as UTF-8, zero padded.
    pub name: [u8; 48], // Offset 80..128 (48 bytes)
}

impl Row for Asset {
    type First64 = Asset64;

    /// Zeroes the first 64 bytes, then copies the id and the name into them, verbatim.
    fn materialise(&mut self) {
        self._64 = Asset64::new_zeroed();
        self._64.id.bytes = self.id.bytes;
        self._64.name = self.name;
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::size_of::<Asset64>() == 64);
const _: () = assert!(std::mem::size_of::<Asset>() == 128);
const _: () = assert!(std::mem::offset_of!(Asset, _64) == 0);
const _: () = assert!(std::mem::offset_of!(Asset, id) == 64);
const _: () = assert!(std::mem::offset_of!(Asset, name) == 80);

impl Stored for Asset {
    const FILE: &'static str = "asset";
    const FRESH: bool = false;
    type Needs<'a> = ();

    fn after_open(_rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        Ok(())
    }
}
