use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Slot64 {
    /// The person it is for: the person's id.
    pub person: u64, // Offset 0..8   (8 bytes)
    /// The first day of the slot, days since 1970; 0 = from the start of care.
    pub start: i32, // Offset 8..12  (4 bytes)
    /// The last day of the slot, days since 1970; 0 = until further notice.
    pub stop: i32, // Offset 12..16 (4 bytes)
    /// The earliest the visit may start, minutes after midnight.
    pub earliest: u16, // Offset 16..18 (2 bytes)
    /// The latest the visit may start, minutes after midnight.
    pub latest: u16, // Offset 18..20 (2 bytes)
    /// How long the visit lasts, in minutes.
    pub minutes: u16, // Offset 20..22 (2 bytes)
    /// How it repeats: one of the REPEATS_ consts.
    pub repeats: u8, // Offset 22..23 (1 byte)
    /// With REPEATS_WEEKLY, the days it happens, one bit each: the DAY_ consts; otherwise 0.
    pub days: u8, // Offset 23..24 (1 byte)
    /// How many carers the visit needs at once.
    pub carers: u8, // Offset 24..25 (1 byte)
    /// With REPEATS_ON_DEMAND, the days of warning it usually comes with; otherwise 0.
    pub notice_days: u8, // Offset 25..26 (1 byte)
    /// With REPEATS_ON_DEMAND, roughly how many times a year it is asked for; otherwise 0.
    pub per_year: u8, // Offset 26..27 (1 byte)
    /// How bad a missed visit is, 1 (bad but recoverable) to 10 (irreversible harm).
    pub importance: u8, // Offset 27..28 (1 byte)
    /// The start they would like, minutes after midnight, between earliest and latest.
    pub ideal: u16, // Offset 28..30 (2 bytes)
    /// The earliest it may start with their agreement, minutes after midnight; 0 = never earlier than earliest.
    pub agreed_earliest: u16, // Offset 30..32 (2 bytes)
    /// The latest it may start with their agreement, minutes after midnight; 0 = never later than latest.
    pub agreed_latest: u16, // Offset 32..34 (2 bytes)
    /// The carers it accepts: one of the GENDER_ consts.
    pub gender: u8, // Offset 34..35 (1 byte)
    /// What sort of visit: one of the KIND_ consts.
    pub kind: u8, // Offset 35..36 (1 byte)
    /// Unused.
    pub _pad: [u8; 4], // Offset 36..40 (4 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 40..48 (8 bytes)
    /// Unused.
    pub _pad_after_id: [u8; 16], // Offset 48..64 (16 bytes)
}

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Slot {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Slot64, // Offset 0..64    (64 bytes)
    /// The person it is for: the person's id.
    pub person: u64, // Offset 64..72   (8 bytes)
    /// The server clock when it was added or last changed, ms since 1970.
    pub time: i64, // Offset 72..80   (8 bytes)
    /// The first day of the slot, days since 1970; 0 = from the start of care.
    pub start: i32, // Offset 80..84   (4 bytes)
    /// The last day of the slot, days since 1970; 0 = until further notice.
    pub stop: i32, // Offset 84..88   (4 bytes)
    /// The earliest the visit may start, minutes after midnight.
    pub earliest: u16, // Offset 88..90   (2 bytes)
    /// The latest the visit may start, minutes after midnight.
    pub latest: u16, // Offset 90..92   (2 bytes)
    /// How long the visit lasts, in minutes.
    pub minutes: u16, // Offset 92..94   (2 bytes)
    /// How it repeats: one of the REPEATS_ consts.
    pub repeats: u8, // Offset 94..95   (1 byte)
    /// With REPEATS_WEEKLY, the days it happens, one bit each: the DAY_ consts; otherwise 0.
    pub days: u8, // Offset 95..96   (1 byte)
    /// Who added or last changed it.
    pub who: [u8; 32], // Offset 96..128  (32 bytes)
    /// How many carers the visit needs at once.
    pub carers: u8, // Offset 128..129 (1 byte)
    /// With REPEATS_ON_DEMAND, the days of warning it usually comes with; otherwise 0.
    pub notice_days: u8, // Offset 129..130 (1 byte)
    /// With REPEATS_ON_DEMAND, roughly how many times a year it is asked for; otherwise 0.
    pub per_year: u8, // Offset 130..131 (1 byte)
    /// How bad a missed visit is, 1 (bad but recoverable) to 10 (irreversible harm).
    pub importance: u8, // Offset 131..132 (1 byte)
    /// The start they would like, minutes after midnight, between earliest and latest.
    pub ideal: u16, // Offset 132..134 (2 bytes)
    /// The earliest it may start with their agreement, minutes after midnight; 0 = never earlier than earliest.
    pub agreed_earliest: u16, // Offset 134..136 (2 bytes)
    /// The latest it may start with their agreement, minutes after midnight; 0 = never later than latest.
    pub agreed_latest: u16, // Offset 136..138 (2 bytes)
    /// The carers it accepts: one of the GENDER_ consts.
    pub gender: u8, // Offset 138..139 (1 byte)
    /// What sort of visit: one of the KIND_ consts.
    pub kind: u8, // Offset 139..140 (1 byte)
    /// The most minutes a carer may arrive after the visit's planned start.
    pub late_minutes: u8, // Offset 140..141 (1 byte)
    /// The most minutes a carer may leave before the visit's end; 0 = not at all.
    pub early_leave_minutes: u8, // Offset 141..142 (1 byte)
    /// Unused.
    pub _pad: [u8; 2], // Offset 142..144 (2 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 144..152 (8 bytes)
    /// Unused.
    pub _pad_after_id: [u8; 40], // Offset 152..192 (40 bytes)
}

impl Slot {
    /// Every day.
    pub const REPEATS_DAILY: u8 = 1;
    /// Every week, on the days in days.
    pub const REPEATS_WEEKLY: u8 = 2;
    /// Only when asked for: each booking comes with its own date.
    pub const REPEATS_ON_DEMAND: u8 = 3;

    pub const DAY_MONDAY: u8 = 1;
    pub const DAY_TUESDAY: u8 = 2;
    pub const DAY_WEDNESDAY: u8 = 4;
    pub const DAY_THURSDAY: u8 = 8;
    pub const DAY_FRIDAY: u8 = 16;
    pub const DAY_SATURDAY: u8 = 32;
    pub const DAY_SUNDAY: u8 = 64;

    pub const GENDER_ANY: u8 = 0;
    pub const GENDER_FEMALE: u8 = 1;
    pub const GENDER_MALE: u8 = 2;

    /// A call at home, for personal care, meals or medicine.
    pub const KIND_VISIT: u8 = 1;
    /// Several hours of support in one go.
    pub const KIND_LONG_HOURS: u8 = 2;
    /// A carer sleeps over, woken only if needed.
    pub const KIND_SLEEP_IN: u8 = 3;
    /// A carer stays awake through the night.
    pub const KIND_WAKING_NIGHT: u8 = 4;
    /// A carer lives in for days at a time.
    pub const KIND_LIVE_IN: u8 = 5;
    /// Company and supervision while the family carer is out.
    pub const KIND_SITTING: u8 = 6;
    /// Going out with them, such as to shops or appointments.
    pub const KIND_COMMUNITY: u8 = 7;
    /// A check by phone instead of a visit.
    pub const KIND_PHONE_CHECK: u8 = 8;
}

impl Row for Slot {
    type First64 = Slot64;

    /// Zeroes the first 64 bytes, then copies into them the record's fields of the same names, verbatim.
    fn materialise(&mut self) {
        self._64 = Slot64::new_zeroed();
        self._64.id = self.id;
        self._64.person = self.person;
        self._64.start = self.start;
        self._64.stop = self.stop;
        self._64.earliest = self.earliest;
        self._64.latest = self.latest;
        self._64.minutes = self.minutes;
        self._64.repeats = self.repeats;
        self._64.days = self.days;
        self._64.carers = self.carers;
        self._64.notice_days = self.notice_days;
        self._64.per_year = self.per_year;
        self._64.importance = self.importance;
        self._64.ideal = self.ideal;
        self._64.agreed_earliest = self.agreed_earliest;
        self._64.agreed_latest = self.agreed_latest;
        self._64.gender = self.gender;
        self._64.kind = self.kind;
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::size_of::<Slot>() == 192);
const _: () = assert!(std::mem::offset_of!(Slot, _64) == 0);

impl Stored for Slot {
    const FILE: &'static str = "slot";
    const FRESH: bool = false;
    type Needs<'a> = ();

    fn after_open(_rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        Ok(())
    }
}
