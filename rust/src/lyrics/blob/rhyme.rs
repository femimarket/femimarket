use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Rhyme64 {
    /// The first word: row n of the part table is part n.
    pub a_part: u64, // Offset 0..8   (8 bytes)
    /// The word it rhymes with: row n of the part table is part n.
    pub b_part: u64, // Offset 8..16  (8 bytes)
    /// How closely they rhyme: one of the KIND_ consts.
    pub kind: u8, // Offset 16..17 (1 byte)
    /// Whether it was taken out: one of the REMOVED_ consts.
    pub removed: u8, // Offset 17..18 (1 byte)
    /// Unused.
    pub _pad: [u8; 46], // Offset 18..64 (46 bytes)
}

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Rhyme {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Rhyme64, // Offset 0..64   (64 bytes)
    /// This row's own id: its place in the table, from 1, given when it is written and never changed.
    pub id: u64, // Offset 64..72  (8 bytes)
    /// The first word: row n of the part table is part n.
    pub a_part: u64, // Offset 72..80  (8 bytes)
    /// The word it rhymes with: row n of the part table is part n.
    pub b_part: u64, // Offset 80..88  (8 bytes)
    /// How closely they rhyme: one of the KIND_ consts.
    pub kind: u8, // Offset 88..89  (1 byte)
    /// Whether it was taken out: one of the REMOVED_ consts.
    pub removed: u8, // Offset 89..90  (1 byte)
    /// Unused.
    pub _pad: [u8; 38], // Offset 90..128 (38 bytes)
}

impl Rhyme {
    pub const KIND_PERFECT: u8 = 1;
    pub const KIND_FAMILY: u8 = 2;
    pub const KIND_ADDITIVE: u8 = 3;
    pub const KIND_SUBTRACTIVE: u8 = 4;
    pub const KIND_ASSONANCE: u8 = 5;
    pub const KIND_CONSONANCE: u8 = 6;

    pub const REMOVED_NO: u8 = 0;
    pub const REMOVED_YES: u8 = 1;
}

impl Row for Rhyme {
    type First64 = Rhyme64;

    /// Zeroes the first 64 bytes, then copies both parts, the kind and removed into them, verbatim.
    fn materialise(&mut self) {
        self._64 = Rhyme64::new_zeroed();
        self._64.a_part = self.a_part;
        self._64.b_part = self.b_part;
        self._64.kind = self.kind;
        self._64.removed = self.removed;
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::size_of::<Rhyme>() == 128);
const _: () = assert!(std::mem::offset_of!(Rhyme, _64) == 0);

impl Stored for Rhyme {
    const FILE: &'static str = "rhyme";
    const FRESH: bool = false;
    type Needs<'a> = ();

    fn after_open(_rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        Ok(())
    }
}
