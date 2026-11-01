use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Log64 {
    /// The server clock when the row was written, ms since 1970.
    pub time: i64, // Offset 0..8   (8 bytes)
    /// The page open it belongs to; 0 when unknown.
    pub session: u64, // Offset 8..16  (8 bytes)
    /// The page's counter of its calls in that session.
    pub request: u32, // Offset 16..20 (4 bytes)
    /// How long the call took; on a LAUNCHED row from a sheet, the time from opening the sheet to launch, in ms.
    pub ms: u32, // Offset 20..24 (4 bytes)
    /// Apps answered or shown; on a SEARCHED row, the apps that matched.
    pub results: u32, // Offset 24..28 (4 bytes)
    /// The status answered.
    pub status: u16, // Offset 28..30 (2 bytes)
    /// What happened: one of the KIND_ consts.
    pub kind: u8, // Offset 30..31 (1 byte)
    /// How it was reached: one of the VIA_ consts.
    pub via: u8, // Offset 31..32 (1 byte)
    /// The caller's address.
    pub ip: [u8; 16], // Offset 32..48 (16 bytes)
    /// Unused.
    pub _pad: [u8; 16], // Offset 48..64 (16 bytes)
}

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Log {
    /// The first 64 bytes: copies of the fields a log query reads.
    _64: Log64, // Offset 0..64    (64 bytes)
    /// The server clock when the row was written, ms since 1970.
    pub time: i64, // Offset 64..72   (8 bytes)
    /// The page open it belongs to; 0 when unknown.
    pub session: u64, // Offset 72..80   (8 bytes)
    /// The page's counter of its calls in that session.
    pub request: u32, // Offset 80..84   (4 bytes)
    /// How long the call took; on a LAUNCHED row from a sheet, the time from opening the sheet to launch, in ms.
    pub ms: u32, // Offset 84..88   (4 bytes)
    /// Apps answered or shown; on a SEARCHED row, the apps that matched.
    pub results: u32, // Offset 88..92   (4 bytes)
    /// The status answered.
    pub status: u16, // Offset 92..94   (2 bytes)
    /// What happened: one of the KIND_ consts.
    pub kind: u8, // Offset 94..95   (1 byte)
    /// How it was reached: one of the VIA_ consts.
    pub via: u8, // Offset 95..96   (1 byte)
    /// Who called.
    pub who: [u8; 32], // Offset 96..128  (32 bytes)
    /// The caller's address.
    pub ip: [u8; 16], // Offset 128..144 (16 bytes)
    /// The path of the app it concerns, as index.hcl names it; empty when none.
    pub app: [u8; 64], // Offset 144..208 (64 bytes)
    /// The category it concerns; empty when none.
    pub category: [u8; 32], // Offset 208..240 (32 bytes)
    /// The query as it was sent, or the text typed in search, its first 256 bytes.
    pub query: [u8; 256], // Offset 240..496 (256 bytes)
    /// The error text, its first 144 bytes.
    pub error: [u8; 144], // Offset 496..640 (144 bytes)
}

const _: () = assert!(std::mem::size_of::<Log64>() == 64);
const _: () = assert!(std::mem::size_of::<Log>() == 640);

impl Log {
    pub const KIND_PAGE: u8 = 1;
    pub const KIND_EVENT: u8 = 2;
    pub const KIND_PROBLEM: u8 = 3;
    pub const KIND_FILE: u8 = 4;
    pub const KIND_OPENED: u8 = 10;
    pub const KIND_OPENED_CATEGORY: u8 = 11;
    pub const KIND_OPENED_SHEET: u8 = 12;
    pub const KIND_LAUNCHED: u8 = 13;
    pub const KIND_PINNED: u8 = 14;
    pub const KIND_UNPINNED: u8 = 15;
    pub const KIND_CLEARED_RECENT: u8 = 16;
    pub const KIND_SEARCHED: u8 = 17;
    pub const KIND_OPENED_SOURCE: u8 = 18;
    pub const KIND_VIDEO_FAILED: u8 = 19;

    pub const VIA_NONE: u8 = 0;
    pub const VIA_TAP: u8 = 1;
    pub const VIA_LONG_PRESS: u8 = 2;
    pub const VIA_SHEET: u8 = 3;
    pub const VIA_PINNED: u8 = 4;
    pub const VIA_RECENT: u8 = 5;
}

impl Row for Log {
    type First64 = Log64;

    /// Zeroes the first 64 bytes, then copies into them the record's fields of the same names: the same record
    /// always gives the same bytes.
    fn materialise(&mut self) {
        self._64 = Log64::new_zeroed();
        self._64.time = self.time;
        self._64.session = self.session;
        self._64.request = self.request;
        self._64.ms = self.ms;
        self._64.results = self.results;
        self._64.status = self.status;
        self._64.kind = self.kind;
        self._64.via = self.via;
        self._64.ip = self.ip;
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::offset_of!(Log, _64) == 0);

impl Stored for Log {
    const FILE: &'static str = "log";
    const FRESH: bool = false;
    type Needs<'a> = ();

    fn after_open(_rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        Ok(())
    }
}
