use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Log64 {
    /// The server clock when the row was written, ms since 1970.
    pub time: i64, // Offset 0..8   (8 bytes)
    /// The page open it belongs to; 0 when unknown.
    pub session: u64, // Offset 8..16  (8 bytes)
    /// The song it concerns; 0 = none.
    pub song: u64, // Offset 16..24 (8 bytes)
    /// The page's counter of its calls in that session.
    pub request: u32, // Offset 24..28 (4 bytes)
    /// How long the call took or the page waited, in ms.
    pub ms: u32, // Offset 28..32 (4 bytes)
    /// Songs answered or shown; on a PROBLEM row, the refused input's full byte length.
    pub results: u32, // Offset 32..36 (4 bytes)
    /// The status answered.
    pub status: u16, // Offset 36..38 (2 bytes)
    /// What happened: one of the KIND_ consts.
    pub kind: u8, // Offset 38..39 (1 byte)
    /// The caller's address.
    pub ip: [u8; 16], // Offset 39..55 (16 bytes)
    /// Unused.
    pub _pad: [u8; 9], // Offset 55..64 (9 bytes)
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
    /// The song it concerns; 0 = none.
    pub song: u64, // Offset 80..88   (8 bytes)
    /// The page's counter of its calls in that session.
    pub request: u32, // Offset 88..92   (4 bytes)
    /// How long the call took or the page waited, in ms.
    pub ms: u32, // Offset 92..96   (4 bytes)
    /// Songs answered or shown; on a PROBLEM row, the refused input's full byte length.
    pub results: u32, // Offset 96..100  (4 bytes)
    /// The status answered.
    pub status: u16, // Offset 100..102 (2 bytes)
    /// What happened: one of the KIND_ consts.
    pub kind: u8, // Offset 102..103 (1 byte)
    /// Unused.
    pub _pad: [u8; 9], // Offset 103..112 (9 bytes)
    /// Who called.
    pub who: [u8; 32], // Offset 112..144 (32 bytes)
    /// The caller's address.
    pub ip: [u8; 16], // Offset 144..160 (16 bytes)
    /// The query as it was sent, its first 256 bytes.
    pub query: [u8; 256], // Offset 160..416 (256 bytes)
    /// The error text, its first 224 bytes.
    pub error: [u8; 224], // Offset 416..640 (224 bytes)
}

const _: () = assert!(std::mem::size_of::<Log64>() == 64);
const _: () = assert!(std::mem::size_of::<Log>() == 640);

impl Log {
    pub const KIND_PAGE: u8 = 2;
    pub const KIND_SEARCH: u8 = 3;
    pub const KIND_IMAGE: u8 = 4;
    pub const KIND_AUDIO: u8 = 5;
    pub const KIND_PROBLEM: u8 = 6;
    pub const KIND_STARTED: u8 = 7;
    pub const KIND_RATE: u8 = 8;
    pub const KIND_EVENT: u8 = 9;
    pub const KIND_OPENED: u8 = 10;
    pub const KIND_SEARCHED: u8 = 11;
    pub const KIND_SHOWED_MORE: u8 = 12;
    pub const KIND_TAPPED_PLAY: u8 = 13;
    pub const KIND_TAPPED_PAUSE: u8 = 14;
    pub const KIND_OPENED_STUDIO: u8 = 15;
    pub const KIND_OPENED_UPLOAD: u8 = 16;
    pub const KIND_TRIED_AGAIN: u8 = 17;
    pub const KIND_RATED: u8 = 18;
    pub const KIND_SONG: u8 = 19;
    pub const KIND_LIKE: u8 = 20;
    pub const KIND_OPENED_PLAYER: u8 = 21;
}

impl Row for Log {
    type First64 = Log64;

    /// Zeroes the first 64 bytes, then copies into them the record's fields of the same names: the same record
    /// always gives the same bytes.
    fn materialise(&mut self) {
        self._64 = Log64::new_zeroed();
        self._64.time = self.time;
        self._64.session = self.session;
        self._64.song = self.song;
        self._64.request = self.request;
        self._64.ms = self.ms;
        self._64.results = self.results;
        self._64.status = self.status;
        self._64.kind = self.kind;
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
