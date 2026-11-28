use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Line64 {
    /// The entry it is a line of: the entry's id.
    pub entry: u64, // Offset 0..8   (8 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 8..16  (8 bytes)
    /// The phone's clock when the line was added, ms since 1970: with entry, what a send repeated matches.
    pub made: i64, // Offset 16..24 (8 bytes)
    /// Its place in the entry, from 0 at the top.
    pub position: u16, // Offset 24..26 (2 bytes)
    /// The component it is drawn with: one of the COMPONENT_ consts.
    pub component: u8, // Offset 26..27 (1 byte)
    /// 1 once the person took the line off the entry; 0 while it is on it.
    pub removed: u8, // Offset 27..28 (1 byte)
    /// Unused.
    pub _pad: [u8; 4], // Offset 28..32 (4 bytes)
    /// Whose line it is: their login name, up to its first zero byte.
    pub who: [u8; 32], // Offset 32..64 (32 bytes)
}

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Line {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Line64, // Offset 0..64    (64 bytes)
    /// The entry it is a line of: the entry's id.
    pub entry: u64, // Offset 64..72   (8 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 72..80   (8 bytes)
    /// The phone's clock when the line was added, ms since 1970: with entry, what a send repeated matches.
    pub made: i64, // Offset 80..88   (8 bytes)
    /// The server's clock when it was last saved, ms since 1970.
    pub time: i64, // Offset 88..96   (8 bytes)
    /// A Number line's value, in thousandths, such as 12400 for 12.4.
    pub number: i64, // Offset 96..104  (8 bytes)
    /// A Length of time line's value, in minutes.
    pub minutes: u32, // Offset 104..108 (4 bytes)
    /// A Time span line's start, minutes after midnight; -1 = not set.
    pub start: i16, // Offset 108..110 (2 bytes)
    /// A Time span line's end, minutes after midnight; -1 = not set. An end before the start is the next morning.
    pub end: i16, // Offset 110..112 (2 bytes)
    /// Its place in the entry, from 0 at the top.
    pub position: u16, // Offset 112..114 (2 bytes)
    /// The component it is drawn with: one of the COMPONENT_ consts.
    pub component: u8, // Offset 114..115 (1 byte)
    /// 1 once the person took the line off the entry; 0 while it is on it.
    pub removed: u8, // Offset 115..116 (1 byte)
    /// A Length of time line: 1 when its length is taken off the worked time, as a break is.
    pub subtracts: u8, // Offset 116..117 (1 byte)
    /// Unused.
    pub _pad: [u8; 3], // Offset 117..120 (3 bytes)
    /// Whose line it is: their login name, up to its first zero byte.
    pub who: [u8; 32], // Offset 120..152 (32 bytes)
    /// The line's name as the person wrote it, up to its first zero byte.
    pub name: [u8; 64], // Offset 152..216 (64 bytes)
    /// A Name or Text line's value, up to its first zero byte.
    pub text: [u8; 256], // Offset 216..472 (256 bytes)
    /// A Number line's unit as the person wrote it, up to its first zero byte.
    pub unit: [u8; 32], // Offset 472..504 (32 bytes)
    /// Unused.
    pub _pad2: [u8; 8], // Offset 504..512 (8 bytes)
}

impl Line {
    /// A start and an end.
    pub const COMPONENT_TIME_SPAN: u8 = 1;
    /// A length of time.
    pub const COMPONENT_LENGTH: u8 = 2;
    /// One number.
    pub const COMPONENT_NUMBER: u8 = 3;
    /// Named things with an amount each: rows of item.
    pub const COMPONENT_ITEMS: u8 = 4;
    /// One name.
    pub const COMPONENT_NAME: u8 = 5;
    /// Photos: rows of item, each with a photo.
    pub const COMPONENT_PHOTOS: u8 = 6;
    /// Things to tick off: rows of item.
    pub const COMPONENT_CHECKLIST: u8 = 7;
    /// Free text.
    pub const COMPONENT_TEXT: u8 = 8;
}

impl Row for Line {
    type First64 = Line64;

    /// Zeroes the first 64 bytes, then copies into them the record's fields of the same names, verbatim.
    fn materialise(&mut self) {
        self._64 = Line64::new_zeroed();
        self._64.entry = self.entry;
        self._64.id = self.id;
        self._64.made = self.made;
        self._64.position = self.position;
        self._64.component = self.component;
        self._64.removed = self.removed;
        self._64.who = self.who;
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::size_of::<Line>() == 512);
const _: () = assert!(std::mem::offset_of!(Line, _64) == 0);

impl Stored for Line {
    const FILE: &'static str = "line";
    const FRESH: bool = false;
    type Needs<'a> = ();

    fn after_open(_rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        Ok(())
    }
}
