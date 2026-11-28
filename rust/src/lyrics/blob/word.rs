use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Word64 {
    /// The word as written, case kept, zero padded: "Love" and "love" are two words.
    pub text: [u8; 56], // Offset 0..56  (56 bytes)
    /// Its language: row n of the language table is language n; the same text in two languages is two words.
    pub language: u32, // Offset 56..60 (4 bytes)
    /// Unused.
    pub _pad: [u8; 4], // Offset 60..64 (4 bytes)
}

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Word {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Word64, // Offset 0..64    (64 bytes)
    /// This row's own id: its place in the table, from 1, given when it is written and never changed.
    pub id: u64, // Offset 64..72   (8 bytes)
    /// The word as written, case kept, zero padded: "Love" and "love" are two words.
    pub text: [u8; 56], // Offset 72..128  (56 bytes)
    /// Its language: row n of the language table is language n; the same text in two languages is two words.
    pub language: u32, // Offset 128..132 (4 bytes)
    /// Unused.
    pub _pad: [u8; 60], // Offset 132..192 (60 bytes)
}

impl Row for Word {
    type First64 = Word64;

    /// Zeroes the first 64 bytes, then copies the text and the language into them, verbatim.
    fn materialise(&mut self) {
        self._64 = Word64::new_zeroed();
        self._64.text = self.text;
        self._64.language = self.language;
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::size_of::<Word>() == 192);
const _: () = assert!(std::mem::offset_of!(Word, _64) == 0);

impl Stored for Word {
    const FILE: &'static str = "word";
    const FRESH: bool = false;
    type Needs<'a> = ();

    fn after_open(_rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        Ok(())
    }
}
