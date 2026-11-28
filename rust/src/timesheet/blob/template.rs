use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Template64 {
    /// The phone's clock when the template was built, ms since 1970: with who and position, what a send repeated
    /// matches, and what the template's lines share.
    pub made: i64, // Offset 0..8   (8 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 8..16  (8 bytes)
    /// The line's place in the template, from 0 at the top.
    pub position: u16, // Offset 16..18 (2 bytes)
    /// The component the line is drawn with: one of the Line COMPONENT_ consts.
    pub component: u8, // Offset 18..19 (1 byte)
    /// A Length of time line: 1 when its length is taken off the worked time.
    pub subtracts: u8, // Offset 19..20 (1 byte)
    /// Unused.
    pub _pad: [u8; 4], // Offset 20..24 (4 bytes)
    /// Who built the template: their login name, up to its first zero byte.
    pub who: [u8; 32], // Offset 24..56 (32 bytes)
    /// The server's clock when it was saved, ms since 1970.
    pub time: i64, // Offset 56..64 (8 bytes)
}

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Template {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Template64, // Offset 0..64    (64 bytes)
    /// The phone's clock when the template was built, ms since 1970: with who and position, what a send repeated
    /// matches, and what the template's lines share.
    pub made: i64, // Offset 64..72   (8 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 72..80   (8 bytes)
    /// The server's clock when it was saved, ms since 1970.
    pub time: i64, // Offset 80..88   (8 bytes)
    /// The line's place in the template, from 0 at the top.
    pub position: u16, // Offset 88..90   (2 bytes)
    /// The component the line is drawn with: one of the Line COMPONENT_ consts.
    pub component: u8, // Offset 90..91   (1 byte)
    /// A Length of time line: 1 when its length is taken off the worked time.
    pub subtracts: u8, // Offset 91..92   (1 byte)
    /// Unused.
    pub _pad: [u8; 4], // Offset 92..96   (4 bytes)
    /// Who built the template: their login name, up to its first zero byte.
    pub who: [u8; 32], // Offset 96..128  (32 bytes)
    /// The template's name as its builder wrote it, up to its first zero byte.
    pub template: [u8; 64], // Offset 128..192 (64 bytes)
    /// The line's name as its builder wrote it, up to its first zero byte.
    pub name: [u8; 64], // Offset 192..256 (64 bytes)
    /// A Number line's unit as its builder wrote it, up to its first zero byte.
    pub unit: [u8; 32], // Offset 256..288 (32 bytes)
    /// Unused.
    pub _pad2: [u8; 32], // Offset 288..320 (32 bytes)
}

impl Row for Template {
    type First64 = Template64;

    /// Zeroes the first 64 bytes, then copies into them the record's fields of the same names, verbatim.
    fn materialise(&mut self) {
        self._64 = Template64::new_zeroed();
        self._64.made = self.made;
        self._64.id = self.id;
        self._64.position = self.position;
        self._64.component = self.component;
        self._64.subtracts = self.subtracts;
        self._64.who = self.who;
        self._64.time = self.time;
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::size_of::<Template>() == 320);
const _: () = assert!(std::mem::offset_of!(Template, _64) == 0);

impl Stored for Template {
    const FILE: &'static str = "template";
    const FRESH: bool = false;
    type Needs<'a> = ();

    fn after_open(_rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        Ok(())
    }
}
