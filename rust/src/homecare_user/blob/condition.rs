use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Condition64 {
    /// The person it is for: the person's id.
    pub person: u64, // Offset 0..8   (8 bytes)
    /// The SNOMED CT concept id, such as 13645005 for COPD.
    pub snomed: u64, // Offset 8..16  (8 bytes)
    /// The day it was found, days since 1970; 0 = not known.
    pub since: i32, // Offset 16..20 (4 bytes)
    /// Whether it is still going on: one of the STATUS_ consts.
    pub status: u8, // Offset 20..21 (1 byte)
    /// The side of the body it affects: one of the SIDE_ consts.
    pub side: u8, // Offset 21..22 (1 byte)
    /// Unused.
    pub _pad: [u8; 2], // Offset 22..24 (2 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 24..32 (8 bytes)
    /// Unused.
    pub _pad_after_id: [u8; 32], // Offset 32..64 (32 bytes)
}

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Condition {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Condition64, // Offset 0..64   (64 bytes)
    /// The person it is for: the person's id.
    pub person: u64, // Offset 64..72  (8 bytes)
    /// The SNOMED CT concept id, such as 13645005 for COPD.
    pub snomed: u64, // Offset 72..80  (8 bytes)
    /// The server clock when it was added or last changed, ms since 1970.
    pub time: i64, // Offset 80..88  (8 bytes)
    /// The day it was found, days since 1970; 0 = not known.
    pub since: i32, // Offset 88..92  (4 bytes)
    /// Whether it is still going on: one of the STATUS_ consts.
    pub status: u8, // Offset 92..93  (1 byte)
    /// The side of the body it affects: one of the SIDE_ consts.
    pub side: u8, // Offset 93..94  (1 byte)
    /// Unused.
    pub _pad: [u8; 2], // Offset 94..96  (2 bytes)
    /// Who added or last changed it.
    pub who: [u8; 32], // Offset 96..128 (32 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 128..136 (8 bytes)
}

impl Condition {
    pub const STATUS_ACTIVE: u8 = 1;
    pub const STATUS_RESOLVED: u8 = 2;
    /// Thought likely, not yet confirmed.
    pub const STATUS_SUSPECTED: u8 = 3;
    /// They are dying of it: care is for comfort.
    pub const STATUS_END_OF_LIFE: u8 = 4;

    pub const SIDE_NONE: u8 = 0;
    pub const SIDE_LEFT: u8 = 1;
    pub const SIDE_RIGHT: u8 = 2;
    pub const SIDE_BOTH: u8 = 3;
}

impl Row for Condition {
    type First64 = Condition64;

    /// Zeroes the first 64 bytes, then copies into them the record's fields of the same names, verbatim.
    fn materialise(&mut self) {
        self._64 = Condition64::new_zeroed();
        self._64.id = self.id;
        self._64.person = self.person;
        self._64.snomed = self.snomed;
        self._64.since = self.since;
        self._64.status = self.status;
        self._64.side = self.side;
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::size_of::<Condition>() == 136);
const _: () = assert!(std::mem::offset_of!(Condition, _64) == 0);

impl Stored for Condition {
    const FILE: &'static str = "condition";
    const FRESH: bool = false;
    type Needs<'a> = ();

    fn after_open(_rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        Ok(())
    }
}
