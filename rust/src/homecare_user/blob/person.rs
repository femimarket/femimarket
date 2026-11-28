use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Person64 {
    /// Their date of birth, days since 1970; 0 = not known.
    pub date_of_birth: i32, // Offset 0..4   (4 bytes)
    /// The first day of care, days since 1970.
    pub start: i32, // Offset 4..8   (4 bytes)
    /// Whether care is going on: one of the STATUS_ consts.
    pub status: u8, // Offset 8..9   (1 byte)
    /// Whether to try to restart their heart: one of the RESUSCITATE_ consts.
    pub resuscitate: u8, // Offset 9..10  (1 byte)
    /// Who is visited first when there are too few carers: one of the PRIORITY_ consts.
    pub priority: u8, // Offset 10..11 (1 byte)
    /// Unused.
    pub _pad: [u8; 1], // Offset 11..12 (1 byte)
    /// The day the whole care plan must be reviewed by, days since 1970; past it, the plan is overdue.
    pub review_due: i32, // Offset 12..16 (4 bytes)
    /// Their last name.
    pub last_name: [u8; 48], // Offset 16..64 (48 bytes)
}

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Person {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Person64, // Offset 0..64    (64 bytes)
    /// Their date of birth, days since 1970; 0 = not known.
    pub date_of_birth: i32, // Offset 64..68   (4 bytes)
    /// The first day of care, days since 1970.
    pub start: i32, // Offset 68..72   (4 bytes)
    /// Whether care is going on: one of the STATUS_ consts.
    pub status: u8, // Offset 72..73   (1 byte)
    /// Whether to try to restart their heart: one of the RESUSCITATE_ consts.
    pub resuscitate: u8, // Offset 73..74   (1 byte)
    /// Who is visited first when there are too few carers: one of the PRIORITY_ consts.
    pub priority: u8, // Offset 74..75   (1 byte)
    /// Unused.
    pub _pad: [u8; 1], // Offset 75..76   (1 byte)
    /// The day the whole care plan must be reviewed by, days since 1970; past it, the plan is overdue.
    pub review_due: i32, // Offset 76..80   (4 bytes)
    /// Their last name.
    pub last_name: [u8; 48], // Offset 80..128  (48 bytes)
    /// The server clock when it was added or last changed, ms since 1970.
    pub time: i64, // Offset 128..136 (8 bytes)
    /// Their home's Unique Property Reference Number; 0 = not known.
    pub uprn: u64, // Offset 136..144 (8 bytes)
    /// Their home's row in the geo coord table; 0 = not placed yet.
    pub coord: u64, // Offset 144..152 (8 bytes)
    /// Their landline, all digits with the country code, such as 441932505230; 0 = none.
    pub telephone: u64, // Offset 152..160 (8 bytes)
    /// Their mobile, all digits with the country code; 0 = none.
    pub mobile: u64, // Offset 160..168 (8 bytes)
    /// Their id at their council, such as its social care person id; 0 = none.
    pub authority_id: u64, // Offset 168..176 (8 bytes)
    /// Their NHS number, ten digits; 0 = not known.
    pub nhs_number: u64, // Offset 176..184 (8 bytes)
    /// Unused.
    pub _pad5: [u8; 4], // Offset 184..188 (4 bytes)
    /// The six digits of their National Insurance number; 0 = not known.
    pub ni_number: u32, // Offset 188..192 (4 bytes)
    /// The country they were born in, ISO 3166-1 numeric, such as 826 for the UK; 0 = not known.
    pub birth_country: u16, // Offset 192..194 (2 bytes)
    /// The work they did most of their life, an ISCO-08 unit group, such as 2221 for a nurse; 0 = not known.
    pub occupation: u16, // Offset 194..196 (2 bytes)
    /// Their gender: one of the GENDER_ consts.
    pub gender: u8, // Offset 196..197 (1 byte)
    /// The sex they were registered with at birth: one of the SEX_ consts.
    pub sex_at_birth: u8, // Offset 197..198 (1 byte)
    /// Their pronouns: one of the PRONOUNS_ consts.
    pub pronouns: u8, // Offset 198..199 (1 byte)
    /// Their sexuality: one of the SEXUALITY_ consts.
    pub sexuality: u8, // Offset 199..200 (1 byte)
    /// Their marital status: one of the MARITAL_ consts.
    pub marital: u8, // Offset 200..201 (1 byte)
    /// Their religion: one of the RELIGION_ consts.
    pub religion: u8, // Offset 201..202 (1 byte)
    /// Their church when Christian: one of the DENOMINATION_ consts.
    pub denomination: u8, // Offset 202..203 (1 byte)
    /// Their ethnicity: one of the ETHNICITY_ consts, the 2021 census groups.
    pub ethnicity: u8, // Offset 203..204 (1 byte)
    /// How they like to be talked to: one of the COMMUNICATION_ consts.
    pub communication: u8, // Offset 204..205 (1 byte)
    /// 1: they need an interpreter.
    pub interpreter: u8, // Offset 205..206 (1 byte)
    /// 1: they served in the armed forces.
    pub veteran: u8, // Offset 206..207 (1 byte)
    /// The carers they accept: one of the CARER_ consts.
    pub carer_gender: u8, // Offset 207..208 (1 byte)
    /// Who they live with: one of the LIVES_ consts.
    pub lives: u8, // Offset 208..209 (1 byte)
    /// The pets in the home, one bit each: the PET_ consts.
    pub pets: u8, // Offset 209..210 (1 byte)
    /// Whether they have written down the care they want at the end of life: one of the ADVANCE_CARE_PLAN_ consts.
    pub advance_care_plan: u8, // Offset 210..211 (1 byte)
    /// The most different carers who may visit them in one day, so they see familiar faces; 0 = no limit.
    pub distinct_staff_per_day: u8, // Offset 211..212 (1 byte)
    /// The most of their visits one carer may do in one day; 0 = no limit.
    pub staff_call_per_day: u8, // Offset 212..213 (1 byte)
    /// What they want done when they die: one of the FUNERAL_ consts.
    pub funeral: u8, // Offset 213..214 (1 byte)
    /// How a carer gets in: one of the ENTRY_ consts.
    pub entry: u8, // Offset 214..215 (1 byte)
    /// Unused.
    pub _pad7: [u8; 1], // Offset 215..216 (1 byte)
    /// The two letters before and the one letter after the National Insurance digits, such as YRD.
    pub ni_letters: [u8; 3], // Offset 216..219 (3 bytes)
    /// Their first language, ISO 639-1, such as en or pa.
    pub first_language: [u8; 2], // Offset 219..221 (2 bytes)
    /// Unused.
    pub _pad2: [u8; 3], // Offset 221..224 (3 bytes)
    /// The day the whole care plan was last reviewed, days since 1970; 0 = never.
    pub reviewed: i32, // Offset 224..228 (4 bytes)
    /// The day care ended, days since 1970; 0 = it hasn't ended.
    pub ended: i32, // Offset 228..232 (4 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 232..240 (8 bytes)
    /// Who added or last changed it.
    pub who: [u8; 32], // Offset 240..272 (32 bytes)
    /// Their first name.
    pub first_name: [u8; 32], // Offset 272..304 (32 bytes)
    /// Their middle names.
    pub middle_names: [u8; 32], // Offset 304..336 (32 bytes)
    /// The name they like to be called; zeroes = their first name.
    pub known_as: [u8; 32], // Offset 336..368 (32 bytes)
    /// Their house number or name, and flat.
    pub building: [u8; 32], // Offset 368..400 (32 bytes)
    /// Their street.
    pub street: [u8; 48], // Offset 400..448 (48 bytes)
    /// Their town.
    pub town: [u8; 32], // Offset 448..480 (32 bytes)
    /// Their postcode.
    pub postcode: [u8; 8], // Offset 480..488 (8 bytes)
    /// Their email; zeroes = none.
    pub email: [u8; 64], // Offset 488..552 (64 bytes)
    /// Unused.
    pub _pad4: [u8; 24], // Offset 552..576 (24 bytes)
}

impl Person {
    pub const STATUS_LIVE: u8 = 1;
    /// Care is on hold, such as while they are in hospital.
    pub const STATUS_PAUSED: u8 = 2;
    pub const STATUS_ENDED: u8 = 3;
    pub const STATUS_DIED: u8 = 4;

    pub const RESUSCITATE_NOT_KNOWN: u8 = 0;
    pub const RESUSCITATE_YES: u8 = 1;
    /// A signed form says not to try: do not attempt CPR.
    pub const RESUSCITATE_NO: u8 = 2;

    pub const PRIORITY_NOT_KNOWN: u8 = 0;
    pub const PRIORITY_LOW: u8 = 1;
    pub const PRIORITY_MEDIUM: u8 = 2;
    pub const PRIORITY_HIGH: u8 = 3;

    pub const GENDER_NOT_SAID: u8 = 0;
    pub const GENDER_FEMALE: u8 = 1;
    pub const GENDER_MALE: u8 = 2;
    pub const GENDER_NON_BINARY: u8 = 3;
    pub const GENDER_OTHER: u8 = 4;

    pub const SEX_NOT_SAID: u8 = 0;
    pub const SEX_FEMALE: u8 = 1;
    pub const SEX_MALE: u8 = 2;
    pub const SEX_INTERSEX: u8 = 3;

    pub const PRONOUNS_NOT_SAID: u8 = 0;
    pub const PRONOUNS_SHE: u8 = 1;
    pub const PRONOUNS_HE: u8 = 2;
    pub const PRONOUNS_THEY: u8 = 3;
    /// Use their name only.
    pub const PRONOUNS_NAME: u8 = 4;

    pub const SEXUALITY_NOT_SAID: u8 = 0;
    pub const SEXUALITY_HETEROSEXUAL: u8 = 1;
    pub const SEXUALITY_GAY_OR_LESBIAN: u8 = 2;
    pub const SEXUALITY_BISEXUAL: u8 = 3;
    pub const SEXUALITY_OTHER: u8 = 4;

    pub const MARITAL_NOT_SAID: u8 = 0;
    pub const MARITAL_SINGLE: u8 = 1;
    pub const MARITAL_MARRIED: u8 = 2;
    pub const MARITAL_CIVIL_PARTNERSHIP: u8 = 3;
    pub const MARITAL_LIVING_TOGETHER: u8 = 4;
    pub const MARITAL_SEPARATED: u8 = 5;
    pub const MARITAL_DIVORCED: u8 = 6;
    pub const MARITAL_WIDOWED: u8 = 7;

    pub const RELIGION_NOT_SAID: u8 = 0;
    pub const RELIGION_NONE: u8 = 1;
    pub const RELIGION_CHRISTIAN: u8 = 2;
    pub const RELIGION_BUDDHIST: u8 = 3;
    pub const RELIGION_HINDU: u8 = 4;
    pub const RELIGION_JEWISH: u8 = 5;
    pub const RELIGION_MUSLIM: u8 = 6;
    pub const RELIGION_SIKH: u8 = 7;
    pub const RELIGION_OTHER: u8 = 8;

    pub const DENOMINATION_NONE: u8 = 0;
    pub const DENOMINATION_CHURCH_OF_ENGLAND: u8 = 1;
    pub const DENOMINATION_CATHOLIC: u8 = 2;
    pub const DENOMINATION_METHODIST: u8 = 3;
    pub const DENOMINATION_BAPTIST: u8 = 4;
    pub const DENOMINATION_CHURCH_OF_SCOTLAND: u8 = 5;
    pub const DENOMINATION_ORTHODOX: u8 = 6;
    pub const DENOMINATION_PENTECOSTAL: u8 = 7;
    /// The Church of Jesus Christ of Latter-day Saints.
    pub const DENOMINATION_LATTER_DAY_SAINTS: u8 = 8;
    /// Jehovah's Witnesses: most refuse blood transfusions.
    pub const DENOMINATION_JEHOVAHS_WITNESS: u8 = 9;
    pub const DENOMINATION_OTHER: u8 = 10;

    pub const ETHNICITY_NOT_SAID: u8 = 0;
    pub const ETHNICITY_ASIAN_BANGLADESHI: u8 = 1;
    pub const ETHNICITY_ASIAN_CHINESE: u8 = 2;
    pub const ETHNICITY_ASIAN_INDIAN: u8 = 3;
    pub const ETHNICITY_ASIAN_PAKISTANI: u8 = 4;
    pub const ETHNICITY_ASIAN_OTHER: u8 = 5;
    pub const ETHNICITY_BLACK_AFRICAN: u8 = 6;
    pub const ETHNICITY_BLACK_CARIBBEAN: u8 = 7;
    pub const ETHNICITY_BLACK_OTHER: u8 = 8;
    pub const ETHNICITY_MIXED_WHITE_AND_ASIAN: u8 = 9;
    pub const ETHNICITY_MIXED_WHITE_AND_BLACK_AFRICAN: u8 = 10;
    pub const ETHNICITY_MIXED_WHITE_AND_BLACK_CARIBBEAN: u8 = 11;
    pub const ETHNICITY_MIXED_OTHER: u8 = 12;
    /// English, Welsh, Scottish, Northern Irish or British.
    pub const ETHNICITY_WHITE_BRITISH: u8 = 13;
    pub const ETHNICITY_WHITE_IRISH: u8 = 14;
    pub const ETHNICITY_WHITE_GYPSY_OR_IRISH_TRAVELLER: u8 = 15;
    pub const ETHNICITY_WHITE_ROMA: u8 = 16;
    pub const ETHNICITY_WHITE_OTHER: u8 = 17;
    pub const ETHNICITY_ARAB: u8 = 18;
    pub const ETHNICITY_OTHER: u8 = 19;

    pub const COMMUNICATION_FACE_TO_FACE: u8 = 1;
    pub const COMMUNICATION_PHONE: u8 = 2;
    pub const COMMUNICATION_WRITTEN: u8 = 3;
    pub const COMMUNICATION_LARGE_PRINT: u8 = 4;
    pub const COMMUNICATION_SIGN_LANGUAGE: u8 = 5;
    pub const COMMUNICATION_PICTURES: u8 = 6;
    pub const COMMUNICATION_THROUGH_FAMILY: u8 = 7;

    pub const CARER_ANY: u8 = 0;
    pub const CARER_FEMALE_ONLY: u8 = 1;
    pub const CARER_MALE_ONLY: u8 = 2;
    pub const CARER_FEMALE_PREFERRED: u8 = 3;
    pub const CARER_MALE_PREFERRED: u8 = 4;

    pub const LIVES_NOT_KNOWN: u8 = 0;
    pub const LIVES_ALONE: u8 = 1;
    pub const LIVES_WITH_PARTNER: u8 = 2;
    pub const LIVES_WITH_FAMILY: u8 = 3;
    pub const LIVES_WITH_OTHERS: u8 = 4;

    pub const PET_DOG: u8 = 1;
    pub const PET_CAT: u8 = 2;
    pub const PET_BIRD: u8 = 4;
    pub const PET_OTHER: u8 = 8;

    pub const ADVANCE_CARE_PLAN_NOT_KNOWN: u8 = 0;
    pub const ADVANCE_CARE_PLAN_YES: u8 = 1;
    pub const ADVANCE_CARE_PLAN_NO: u8 = 2;

    pub const FUNERAL_NOT_KNOWN: u8 = 0;
    pub const FUNERAL_BURIAL: u8 = 1;
    pub const FUNERAL_CREMATION: u8 = 2;
    pub const FUNERAL_BODY_DONATION: u8 = 3;
    pub const FUNERAL_UNDECIDED: u8 = 4;

    pub const ENTRY_NOT_KNOWN: u8 = 0;
    /// They open the door themselves.
    pub const ENTRY_THEY_ANSWER: u8 = 1;
    /// Someone they live with opens the door.
    pub const ENTRY_HOUSEHOLD_ANSWERS: u8 = 2;
    /// A key safe outside: its code is given on the rota, never stored here.
    pub const ENTRY_KEY_SAFE: u8 = 3;
    /// The carer holds a key.
    pub const ENTRY_CARER_KEY: u8 = 4;
    /// The door is left unlocked.
    pub const ENTRY_UNLOCKED: u8 = 5;
    /// A warden or concierge lets the carer in.
    pub const ENTRY_CONCIERGE: u8 = 6;
}

impl Row for Person {
    type First64 = Person64;

    /// Zeroes the first 64 bytes, then copies into them the record's fields of the same names, verbatim.
    fn materialise(&mut self) {
        self._64 = Person64::new_zeroed();
        self._64.date_of_birth = self.date_of_birth;
        self._64.start = self.start;
        self._64.status = self.status;
        self._64.resuscitate = self.resuscitate;
        self._64.priority = self.priority;
        self._64.review_due = self.review_due;
        self._64.last_name = self.last_name;
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::size_of::<Person>() == 576);
const _: () = assert!(std::mem::offset_of!(Person, _64) == 0);

impl Stored for Person {
    const FILE: &'static str = "person";
    const FRESH: bool = false;
    type Needs<'a> = ();

    fn after_open(_rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        Ok(())
    }
}
