use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Song64 {
    /// Unused, to make the block a whole number of 64-byte lines.
    pub _pad: [u8; 64], // Offset 0..64 (64 bytes)
}

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Song {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Song64, // Offset 0..64      (64 bytes)
    /// The song's name.
    pub name: [u8; 128], // Offset 64..192    (128 bytes)
    /// The project it belongs to.
    pub project: [u8; 64], // Offset 192..256   (64 bytes)
    /// Its genre.
    pub genre: [u8; 32], // Offset 256..288   (32 bytes)
    /// Its lyrics.
    pub lyrics: [u8; 4096], // Offset 288..4384  (4096 bytes)
    /// Its image's whole file name inside DIR, such as 7.png.
    pub image: [u8; 32], // Offset 4384..4416 (32 bytes)
}

impl Row for Song {
    type First64 = Song64;

    /// Zeroes the first 64 bytes: nothing is cached.
    fn materialise(&mut self) {
        self._64 = Song64::new_zeroed();
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::size_of::<Song>() == 4416);
const _: () = assert!(std::mem::offset_of!(Song, _64) == 0);

impl Stored for Song {
    const FILE: &'static str = "song";
    const FRESH: bool = false;
    type Needs<'a> = ();

    fn after_open(_rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        Ok(())
    }
}
