use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Entry64 {
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 0..8   (8 bytes)
    /// The phone's clock when the entry was made, ms since 1970: with who, what a send repeated matches.
    pub made: i64, // Offset 8..16  (8 bytes)
    /// When it was handed in, ms since 1970; 0 = not handed in. A handed-in entry and its lines never change again.
    pub handed_in: i64, // Offset 16..24 (8 bytes)
    /// The day it is for, days since 1970.
    pub day: i32, // Offset 24..28 (4 bytes)
    /// Unused.
    pub _pad: [u8; 4], // Offset 28..32 (4 bytes)
    /// Whose entry it is: their login name, up to its first zero byte.
    pub who: [u8; 32], // Offset 32..64 (32 bytes)
}

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Entry {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Entry64, // Offset 0..64    (64 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 64..72   (8 bytes)
    /// The phone's clock when the entry was made, ms since 1970: with who, what a send repeated matches.
    pub made: i64, // Offset 72..80   (8 bytes)
    /// When it was handed in, ms since 1970; 0 = not handed in. A handed-in entry and its lines never change again.
    pub handed_in: i64, // Offset 80..88   (8 bytes)
    /// The server's clock when it was last saved, ms since 1970.
    pub time: i64, // Offset 88..96   (8 bytes)
    /// The day it is for, days since 1970.
    pub day: i32, // Offset 96..100  (4 bytes)
    /// Unused.
    pub _pad: [u8; 4], // Offset 100..104 (4 bytes)
    /// Whose entry it is: their login name, up to its first zero byte.
    pub who: [u8; 32], // Offset 104..136 (32 bytes)
    /// Unused.
    pub _pad2: [u8; 56], // Offset 136..192 (56 bytes)
}

impl Row for Entry {
    type First64 = Entry64;

    /// Zeroes the first 64 bytes, then copies into them the record's fields of the same names, verbatim.
    fn materialise(&mut self) {
        self._64 = Entry64::new_zeroed();
        self._64.id = self.id;
        self._64.made = self.made;
        self._64.handed_in = self.handed_in;
        self._64.day = self.day;
        self._64.who = self.who;
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::size_of::<Entry>() == 192);
const _: () = assert!(std::mem::offset_of!(Entry, _64) == 0);

impl Stored for Entry {
    const FILE: &'static str = "entry";
    const FRESH: bool = false;
    type Needs<'a> = ();

    fn after_open(_rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        Ok(())
    }
}
