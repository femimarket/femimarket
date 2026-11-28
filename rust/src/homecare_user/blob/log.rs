use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Log64 {
    /// The server clock when the row was written, ms since 1970.
    pub time: i64, // Offset 0..8   (8 bytes)
    /// The page open it belongs to; 0 when unknown.
    pub session: u64, // Offset 8..16  (8 bytes)
    /// The person it concerns; 0 = none.
    pub person: u64, // Offset 16..24 (8 bytes)
    /// The page's counter of its calls in that session.
    pub request: u32, // Offset 24..28 (4 bytes)
    /// How long the call took or the page waited, in ms.
    pub ms: u32, // Offset 28..32 (4 bytes)
    /// Rows answered or shown; on a PROBLEM row, the refused input's full byte length.
    pub results: u32, // Offset 32..36 (4 bytes)
    /// The status answered.
    pub status: u16, // Offset 36..38 (2 bytes)
    /// What happened: one of the KIND_ consts.
    pub kind: u8, // Offset 38..39 (1 byte)
    /// The caller's address.
    pub ip: [u8; 16], // Offset 39..55 (16 bytes)
    /// Unused.
    pub _pad: [u8; 1], // Offset 55..56 (1 byte)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 56..64 (8 bytes)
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
    /// The person it concerns; 0 = none.
    pub person: u64, // Offset 80..88   (8 bytes)
    /// The page's counter of its calls in that session.
    pub request: u32, // Offset 88..92   (4 bytes)
    /// How long the call took or the page waited, in ms.
    pub ms: u32, // Offset 92..96   (4 bytes)
    /// Rows answered or shown; on a PROBLEM row, the refused input's full byte length.
    pub results: u32, // Offset 96..100  (4 bytes)
    /// The status answered.
    pub status: u16, // Offset 100..102 (2 bytes)
    /// What happened: one of the KIND_ consts.
    pub kind: u8, // Offset 102..103 (1 byte)
    /// The table it concerns: one of the TABLE_ consts.
    pub table: u8, // Offset 103..104 (1 byte)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 104..112 (8 bytes)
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
    pub const KIND_PAGE: u8 = 1;
    pub const KIND_EVENT: u8 = 2;
    pub const KIND_PROBLEM: u8 = 3;
    pub const KIND_OPENED: u8 = 10;
    pub const KIND_SEARCHED: u8 = 11;
    pub const KIND_OPENED_PERSON: u8 = 12;
    pub const KIND_ADDED: u8 = 13;
    pub const KIND_CHANGED: u8 = 14;
    pub const KIND_STOPPED: u8 = 15;
    pub const KIND_PRINTED: u8 = 16;

    pub const TABLE_NONE: u8 = 0;
    pub const TABLE_PERSON: u8 = 1;
    pub const TABLE_CONTACT: u8 = 2;
    pub const TABLE_HEALTH: u8 = 3;
    pub const TABLE_CONDITION: u8 = 4;
    pub const TABLE_ALLERGY: u8 = 5;
    pub const TABLE_SWALLOWING: u8 = 6;
    pub const TABLE_ABILITY: u8 = 7;
    pub const TABLE_LIKE: u8 = 8;
    pub const TABLE_OUTCOME: u8 = 9;
    pub const TABLE_RISK: u8 = 10;
    pub const TABLE_CAPACITY: u8 = 11;
    pub const TABLE_PLACE: u8 = 12;
    pub const TABLE_TASK: u8 = 13;
    pub const TABLE_WASH: u8 = 14;
    pub const TABLE_TEETH: u8 = 15;
    pub const TABLE_MEAL: u8 = 16;
    pub const TABLE_MEDICINE: u8 = 17;
    pub const TABLE_HOUSEWORK: u8 = 18;
    pub const TABLE_POSITION: u8 = 19;
    pub const TABLE_VITAL: u8 = 20;
    pub const TABLE_SLOT: u8 = 21;
    pub const TABLE_FUNDING: u8 = 22;
}

impl Row for Log {
    type First64 = Log64;

    /// Zeroes the first 64 bytes, then copies into them the record's fields of the same names: the same record
    /// always gives the same bytes.
    fn materialise(&mut self) {
        self._64 = Log64::new_zeroed();
        self._64.id = self.id;
        self._64.time = self.time;
        self._64.session = self.session;
        self._64.person = self.person;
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
