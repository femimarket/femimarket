use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Contact64 {
    /// The person it is for: the person's id.
    pub person: u64, // Offset 0..8   (8 bytes)
    /// Who they are to the person: one of the ROLE_ consts.
    pub role: u8, // Offset 8..9   (1 byte)
    /// Their place in the order to call in an emergency, 1 first; 0 = not called.
    pub call_order: u8, // Offset 9..10  (1 byte)
    /// What they may do, one bit each: the FLAG_ consts.
    pub flags: u8, // Offset 10..11 (1 byte)
    /// Unused.
    pub _pad: [u8; 5], // Offset 11..16 (5 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 16..24 (8 bytes)
    /// Unused.
    pub _pad_after_id: [u8; 40], // Offset 24..64 (40 bytes)
}

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Contact {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Contact64, // Offset 0..64    (64 bytes)
    /// The person it is for: the person's id.
    pub person: u64, // Offset 64..72   (8 bytes)
    /// The server clock when it was added or last changed, ms since 1970.
    pub time: i64, // Offset 72..80   (8 bytes)
    /// Their mobile, all digits with the country code; 0 = none.
    pub mobile: u64, // Offset 80..88   (8 bytes)
    /// Their work number, all digits with the country code; 0 = none.
    pub work: u64, // Offset 88..96   (8 bytes)
    /// Their home number, all digits with the country code; 0 = none.
    pub home: u64, // Offset 96..104  (8 bytes)
    /// Who they are to the person: one of the ROLE_ consts.
    pub role: u8, // Offset 104..105 (1 byte)
    /// Their place in the order to call in an emergency, 1 first; 0 = not called.
    pub call_order: u8, // Offset 105..106 (1 byte)
    /// What they may do, one bit each: the FLAG_ consts.
    pub flags: u8, // Offset 106..107 (1 byte)
    /// Unused.
    pub _pad: [u8; 5], // Offset 107..112 (5 bytes)
    /// The NHS ODS code of their practice, pharmacy or trust, such as H81001; zeroes = none.
    pub ods: [u8; 8], // Offset 112..120 (8 bytes)
    /// Their home's Unique Property Reference Number; 0 = not known.
    pub uprn: u64, // Offset 120..128 (8 bytes)
    /// Who added or last changed it.
    pub who: [u8; 32], // Offset 128..160 (32 bytes)
    /// Their first name.
    pub first_name: [u8; 32], // Offset 160..192 (32 bytes)
    /// Their last name.
    pub last_name: [u8; 48], // Offset 192..240 (48 bytes)
    /// Their email; zeroes = none.
    pub email: [u8; 64], // Offset 240..304 (64 bytes)
    /// Their postcode; zeroes = not known.
    pub postcode: [u8; 8], // Offset 304..312 (8 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 312..320 (8 bytes)
}

impl Contact {
    pub const ROLE_WIFE: u8 = 1;
    pub const ROLE_HUSBAND: u8 = 2;
    pub const ROLE_PARTNER: u8 = 3;
    pub const ROLE_SON: u8 = 4;
    pub const ROLE_DAUGHTER: u8 = 5;
    pub const ROLE_SON_IN_LAW: u8 = 6;
    pub const ROLE_DAUGHTER_IN_LAW: u8 = 7;
    pub const ROLE_BROTHER: u8 = 8;
    pub const ROLE_SISTER: u8 = 9;
    pub const ROLE_GRANDSON: u8 = 10;
    pub const ROLE_GRANDDAUGHTER: u8 = 11;
    pub const ROLE_NEPHEW: u8 = 12;
    pub const ROLE_NIECE: u8 = 13;
    pub const ROLE_PARENT: u8 = 14;
    pub const ROLE_OTHER_FAMILY: u8 = 15;
    pub const ROLE_FRIEND: u8 = 16;
    pub const ROLE_NEIGHBOUR: u8 = 17;
    pub const ROLE_GP: u8 = 30;
    pub const ROLE_PHARMACY: u8 = 31;
    pub const ROLE_DISTRICT_NURSE: u8 = 32;
    pub const ROLE_SPECIALIST_NURSE: u8 = 33;
    pub const ROLE_SOCIAL_WORKER: u8 = 34;
    pub const ROLE_OCCUPATIONAL_THERAPIST: u8 = 35;
    pub const ROLE_PHYSIOTHERAPIST: u8 = 36;
    pub const ROLE_SPEECH_THERAPIST: u8 = 37;
    pub const ROLE_DIETITIAN: u8 = 38;
    pub const ROLE_HOSPICE: u8 = 39;
    /// The NHS Continuing Healthcare team.
    pub const ROLE_CONTINUING_CARE_TEAM: u8 = 40;
    pub const ROLE_MENTAL_HEALTH_TEAM: u8 = 41;
    pub const ROLE_CONSULTANT: u8 = 42;
    pub const ROLE_DENTIST: u8 = 43;
    pub const ROLE_OPTICIAN: u8 = 44;
    pub const ROLE_PODIATRIST: u8 = 45;
    pub const ROLE_FUNERAL_DIRECTOR: u8 = 46;
    pub const ROLE_ADVOCATE: u8 = 47;

    /// Call them in an emergency.
    pub const FLAG_EMERGENCY: u8 = 1;
    pub const FLAG_NEXT_OF_KIN: u8 = 2;
    /// They hold lasting power of attorney for health and welfare.
    pub const FLAG_ATTORNEY_HEALTH: u8 = 4;
    /// They hold lasting power of attorney for property and money.
    pub const FLAG_ATTORNEY_MONEY: u8 = 8;
    /// They hold a key to the home.
    pub const FLAG_HOLDS_KEY: u8 = 16;
    /// They live with the person.
    pub const FLAG_LIVES_WITH: u8 = 32;
    /// They may be told about the person's care.
    pub const FLAG_MAY_BE_TOLD: u8 = 64;
    /// Printed on the medicine chart, such as the GP and the pharmacy.
    pub const FLAG_ON_MEDICINE_CHART: u8 = 128;
}

impl Row for Contact {
    type First64 = Contact64;

    /// Zeroes the first 64 bytes, then copies the person, the role, the call order and the flags into them.
    fn materialise(&mut self) {
        self._64 = Contact64::new_zeroed();
        self._64.id = self.id;
        self._64.person = self.person;
        self._64.role = self.role;
        self._64.call_order = self.call_order;
        self._64.flags = self.flags;
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::size_of::<Contact>() == 320);
const _: () = assert!(std::mem::offset_of!(Contact, _64) == 0);

impl Stored for Contact {
    const FILE: &'static str = "contact";
    const FRESH: bool = false;
    type Needs<'a> = ();

    fn after_open(_rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        Ok(())
    }
}
