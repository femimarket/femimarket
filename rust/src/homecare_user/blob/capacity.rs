use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Capacity64 {
    /// The person it is for: the person's id.
    pub person: u64, // Offset 0..8   (8 bytes)
    /// The day they were assessed, days since 1970.
    pub assessed: i32, // Offset 8..12  (4 bytes)
    /// The first day their liberty is restricted, days since 1970; 0 = not restricted.
    pub liberty_start: i32, // Offset 12..16 (4 bytes)
    /// The last day the restriction is authorised, days since 1970; 0 = not restricted.
    pub liberty_end: i32, // Offset 16..20 (4 bytes)
    /// The decision: one of the DECISION_ consts.
    pub decision: u8, // Offset 20..21 (1 byte)
    /// Whether they can make it themselves: one of the CAPACITY_ consts.
    pub capacity: u8, // Offset 21..22 (1 byte)
    /// What authorises restricting their liberty: one of the LIBERTY_ consts.
    pub liberty: u8, // Offset 22..23 (1 byte)
    /// 1: the regulator was told of the restriction.
    pub regulator_told: u8, // Offset 23..24 (1 byte)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 24..32 (8 bytes)
    /// Unused.
    pub _pad_after_id: [u8; 32], // Offset 32..64 (32 bytes)
}

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Capacity {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Capacity64, // Offset 0..64    (64 bytes)
    /// The person it is for: the person's id.
    pub person: u64, // Offset 64..72   (8 bytes)
    /// The server clock when it was added or last changed, ms since 1970.
    pub time: i64, // Offset 72..80   (8 bytes)
    /// The day they were assessed, days since 1970.
    pub assessed: i32, // Offset 80..84   (4 bytes)
    /// The first day their liberty is restricted, days since 1970; 0 = not restricted.
    pub liberty_start: i32, // Offset 84..88   (4 bytes)
    /// The last day the restriction is authorised, days since 1970; 0 = not restricted.
    pub liberty_end: i32, // Offset 88..92   (4 bytes)
    /// The decision: one of the DECISION_ consts.
    pub decision: u8, // Offset 92..93   (1 byte)
    /// Whether they can make it themselves: one of the CAPACITY_ consts.
    pub capacity: u8, // Offset 93..94   (1 byte)
    /// What authorises restricting their liberty: one of the LIBERTY_ consts.
    pub liberty: u8, // Offset 94..95   (1 byte)
    /// 1: the regulator was told of the restriction.
    pub regulator_told: u8, // Offset 95..96   (1 byte)
    /// Who assessed them: one of the BY_ consts.
    pub assessor: u8, // Offset 96..97   (1 byte)
    /// Who decides for them when they cannot: one of the BY_ consts.
    pub decided_by: u8, // Offset 97..98   (1 byte)
    /// Unused.
    pub _pad: [u8; 2], // Offset 98..100  (2 bytes)
    /// The day the restriction was applied for, days since 1970; 0 = not applied for.
    pub liberty_applied: i32, // Offset 100..104 (4 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 104..112 (8 bytes)
    /// Unused.
    pub _pad2_after_id: [u8; 16], // Offset 112..128 (16 bytes)
    /// Who added or last changed it.
    pub who: [u8; 32], // Offset 128..160 (32 bytes)
    /// Unused.
    pub _pad3: [u8; 32], // Offset 160..192 (32 bytes)
}

impl Capacity {
    pub const DECISION_CARE_AND_SUPPORT: u8 = 1;
    pub const DECISION_PERSONAL_CARE: u8 = 2;
    pub const DECISION_MEDICINE: u8 = 3;
    pub const DECISION_WHERE_TO_LIVE: u8 = 4;
    pub const DECISION_MONEY: u8 = 5;
    pub const DECISION_MEDICAL_TREATMENT: u8 = 6;
    pub const DECISION_RESUSCITATION: u8 = 7;
    pub const DECISION_EATING_AND_DRINKING: u8 = 8;
    pub const DECISION_SAFETY_MEASURES: u8 = 9;
    pub const DECISION_GOING_OUT_ALONE: u8 = 10;
    pub const DECISION_CONTACT_WITH_PEOPLE: u8 = 11;
    pub const DECISION_SHARING_INFORMATION: u8 = 12;

    pub const CAPACITY_NOT_KNOWN: u8 = 0;
    pub const CAPACITY_YES: u8 = 1;
    pub const CAPACITY_NO: u8 = 2;
    /// They can decide some days and not others: ask again each time.
    pub const CAPACITY_COMES_AND_GOES: u8 = 3;

    pub const LIBERTY_NONE: u8 = 0;
    /// Deprivation of Liberty Safeguards.
    pub const LIBERTY_DOLS: u8 = 1;
    pub const LIBERTY_COURT_OF_PROTECTION: u8 = 2;
    /// Liberty Protection Safeguards.
    pub const LIBERTY_LPS: u8 = 3;
    pub const LIBERTY_APPLIED_FOR: u8 = 4;

    pub const BY_NOT_KNOWN: u8 = 0;
    pub const BY_CARE_MANAGER: u8 = 1;
    pub const BY_SOCIAL_WORKER: u8 = 2;
    pub const BY_GP: u8 = 3;
    pub const BY_NURSE: u8 = 4;
    pub const BY_CONSULTANT: u8 = 5;
    pub const BY_ATTORNEY: u8 = 6;
    pub const BY_DEPUTY: u8 = 7;
    pub const BY_BEST_INTERESTS_MEETING: u8 = 8;
    pub const BY_ADVOCATE: u8 = 9;
}

impl Row for Capacity {
    type First64 = Capacity64;

    /// Zeroes the first 64 bytes, then copies into them the record's fields of the same names, verbatim.
    fn materialise(&mut self) {
        self._64 = Capacity64::new_zeroed();
        self._64.id = self.id;
        self._64.person = self.person;
        self._64.assessed = self.assessed;
        self._64.liberty_start = self.liberty_start;
        self._64.liberty_end = self.liberty_end;
        self._64.decision = self.decision;
        self._64.capacity = self.capacity;
        self._64.liberty = self.liberty;
        self._64.regulator_told = self.regulator_told;
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::size_of::<Capacity>() == 192);
const _: () = assert!(std::mem::offset_of!(Capacity, _64) == 0);

impl Stored for Capacity {
    const FILE: &'static str = "capacity";
    const FRESH: bool = false;
    type Needs<'a> = ();

    fn after_open(_rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        Ok(())
    }
}
