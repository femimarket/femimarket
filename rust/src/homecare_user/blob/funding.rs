use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Funding64 {
    /// The person it is for: the person's id.
    pub person: u64, // Offset 0..8   (8 bytes)
    /// The first day this funder pays, days since 1970.
    pub start: i32, // Offset 8..12  (4 bytes)
    /// The last day this funder pays, days since 1970; 0 = until further notice.
    pub stop: i32, // Offset 12..16 (4 bytes)
    /// Its share of the cost, in hundredths of a percent: 10000 = all of it.
    pub share: u16, // Offset 16..18 (2 bytes)
    /// Who pays: one of the FUNDER_ consts.
    pub funder: u8, // Offset 18..19 (1 byte)
    /// What it pays for: one of the SERVICE_ consts.
    pub service: u8, // Offset 19..20 (1 byte)
    /// Unused.
    pub _pad: [u8; 4], // Offset 20..24 (4 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 24..32 (8 bytes)
    /// Unused.
    pub _pad_after_id: [u8; 32], // Offset 32..64 (32 bytes)
}

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Funding {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Funding64, // Offset 0..64    (64 bytes)
    /// The person it is for: the person's id.
    pub person: u64, // Offset 64..72   (8 bytes)
    /// The server clock when it was added or last changed, ms since 1970.
    pub time: i64, // Offset 72..80   (8 bytes)
    /// The first day this funder pays, days since 1970.
    pub start: i32, // Offset 80..84   (4 bytes)
    /// The last day this funder pays, days since 1970; 0 = until further notice.
    pub stop: i32, // Offset 84..88   (4 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 88..96 (8 bytes)
    /// Who added or last changed it.
    pub who: [u8; 32], // Offset 96..128  (32 bytes)
    /// The digits of the council's GSS code, such as 6000001 for E06000001; 0 = not a council.
    pub council: u32, // Offset 128..132 (4 bytes)
    /// Its share of the cost, in hundredths of a percent: 10000 = all of it.
    pub share: u16, // Offset 132..134 (2 bytes)
    /// Who pays: one of the FUNDER_ consts.
    pub funder: u8, // Offset 134..135 (1 byte)
    /// What it pays for: one of the SERVICE_ consts.
    pub service: u8, // Offset 135..136 (1 byte)
    /// Unused.
    pub _pad2: [u8; 1], // Offset 136..137 (1 byte)
    /// The council's country, the letter of its GSS code: one of the COUNCIL_COUNTRY_ consts.
    pub council_country: u8, // Offset 137..138 (1 byte)
    /// The council's band for the care, 1 upwards; 0 = none.
    pub banding: u8, // Offset 138..139 (1 byte)
    /// Unused.
    pub _pad3: [u8; 1], // Offset 139..140 (1 byte)
    /// The NHS ODS code of the NHS body that pays, such as an ICB; zeroes = not the NHS.
    pub ods: [u8; 8], // Offset 140..148 (8 bytes)
    /// Unused.
    pub _pad4: [u8; 44], // Offset 148..192 (44 bytes)
}

impl Funding {
    pub const FUNDER_SELF: u8 = 1;
    pub const FUNDER_COUNCIL: u8 = 2;
    /// NHS Continuing Healthcare or another NHS body.
    pub const FUNDER_NHS: u8 = 3;
    /// The person pays from a council direct payment.
    pub const FUNDER_DIRECT_PAYMENT: u8 = 4;
    pub const FUNDER_FAMILY: u8 = 5;
    pub const FUNDER_INSURER: u8 = 6;
    pub const FUNDER_CHARITY: u8 = 7;

    pub const SERVICE_HOME_CARE: u8 = 1;
    pub const SERVICE_SUPPORTED_LIVING: u8 = 2;
    pub const SERVICE_LIVE_IN: u8 = 3;
    pub const SERVICE_NIGHT_CARE: u8 = 4;
    /// Short-term care to regain skills after hospital.
    pub const SERVICE_REABLEMENT: u8 = 5;
    pub const SERVICE_END_OF_LIFE: u8 = 6;
    /// Care while the family carer has a break.
    pub const SERVICE_RESPITE: u8 = 7;
    pub const SERVICE_COMPLEX_CARE: u8 = 8;

    pub const COUNCIL_COUNTRY_NONE: u8 = 0;
    pub const COUNCIL_COUNTRY_ENGLAND: u8 = b'E';
    pub const COUNCIL_COUNTRY_WALES: u8 = b'W';
    pub const COUNCIL_COUNTRY_SCOTLAND: u8 = b'S';
    pub const COUNCIL_COUNTRY_NORTHERN_IRELAND: u8 = b'N';
}

impl Row for Funding {
    type First64 = Funding64;

    /// Zeroes the first 64 bytes, then copies into them the record's fields of the same names, verbatim.
    fn materialise(&mut self) {
        self._64 = Funding64::new_zeroed();
        self._64.id = self.id;
        self._64.person = self.person;
        self._64.start = self.start;
        self._64.stop = self.stop;
        self._64.share = self.share;
        self._64.funder = self.funder;
        self._64.service = self.service;
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::size_of::<Funding>() == 192);
const _: () = assert!(std::mem::offset_of!(Funding, _64) == 0);

impl Stored for Funding {
    const FILE: &'static str = "funding";
    const FRESH: bool = false;
    type Needs<'a> = ();

    fn after_open(_rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        Ok(())
    }
}
