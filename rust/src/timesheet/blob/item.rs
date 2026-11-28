use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Item64 {
    /// The line it is in: the line's id.
    pub line: u64, // Offset 0..8   (8 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 8..16  (8 bytes)
    /// The phone's clock when the item was added, ms since 1970: with line, what a send repeated matches.
    pub made: i64, // Offset 16..24 (8 bytes)
    /// A Checklist item: 1 once ticked.
    pub done: u8, // Offset 24..25 (1 byte)
    /// 1 once the person took the item off the line; 0 while it is on it.
    pub removed: u8, // Offset 25..26 (1 byte)
    /// Unused.
    pub _pad: [u8; 6], // Offset 26..32 (6 bytes)
    /// Whose item it is: their login name, up to its first zero byte.
    pub who: [u8; 32], // Offset 32..64 (32 bytes)
}

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Item {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Item64, // Offset 0..64    (64 bytes)
    /// The line it is in: the line's id.
    pub line: u64, // Offset 64..72   (8 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 72..80   (8 bytes)
    /// The phone's clock when the item was added, ms since 1970: with line, what a send repeated matches.
    pub made: i64, // Offset 80..88   (8 bytes)
    /// The server's clock when it was last saved, ms since 1970.
    pub time: i64, // Offset 88..96   (8 bytes)
    /// An Items item's amount, in thousandths, such as 6000 for 6.
    pub amount: i64, // Offset 96..104  (8 bytes)
    /// A Checklist item: 1 once ticked.
    pub done: u8, // Offset 104..105 (1 byte)
    /// 1 once the person took the item off the line; 0 while it is on it.
    pub removed: u8, // Offset 105..106 (1 byte)
    /// Unused.
    pub _pad: [u8; 6], // Offset 106..112 (6 bytes)
    /// Whose item it is: their login name, up to its first zero byte.
    pub who: [u8; 32], // Offset 112..144 (32 bytes)
    /// What it is, as the person wrote it, up to its first zero byte.
    pub name: [u8; 64], // Offset 144..208 (64 bytes)
    /// A Photos item's photo: its new file name, the random name the server saved it under, up to its first zero byte.
    pub photo: [u8; 32], // Offset 208..240 (32 bytes)
    /// A Photos item's photo: the file name it had on the phone, up to its first zero byte.
    pub original_name: [u8; 64], // Offset 240..304 (64 bytes)
    /// Unused.
    pub _pad2: [u8; 16], // Offset 304..320 (16 bytes)
}

impl Row for Item {
    type First64 = Item64;

    /// Zeroes the first 64 bytes, then copies into them the record's fields of the same names, verbatim.
    fn materialise(&mut self) {
        self._64 = Item64::new_zeroed();
        self._64.line = self.line;
        self._64.id = self.id;
        self._64.made = self.made;
        self._64.done = self.done;
        self._64.removed = self.removed;
        self._64.who = self.who;
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::size_of::<Item>() == 320);
const _: () = assert!(std::mem::offset_of!(Item, _64) == 0);

impl Stored for Item {
    const FILE: &'static str = "item";
    const FRESH: bool = false;
    type Needs<'a> = ();

    fn after_open(_rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        Ok(())
    }
}
