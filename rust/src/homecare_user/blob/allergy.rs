use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Allergy64 {
    /// The person it is for: the person's id.
    pub person: u64, // Offset 0..8   (8 bytes)
    /// What sets it off, a SNOMED CT substance id, such as 764146007 for penicillin; 0 with none_known.
    pub substance: u64, // Offset 8..16  (8 bytes)
    /// The day the emergency medicine stops working, days since 1970; 0 = none needed.
    pub expiry: i32, // Offset 16..20 (4 bytes)
    /// What happens to them, one bit each: the REACTION_ consts.
    pub reactions: u16, // Offset 20..22 (2 bytes)
    /// What the allergen is: one of the KIND_ consts.
    pub kind: u8, // Offset 22..23 (1 byte)
    /// How bad the reaction is: one of the SEVERITY_ consts.
    pub severity: u8, // Offset 23..24 (1 byte)
    /// 1: they were asked and have no allergy of this kind; substance is then 0.
    pub none_known: u8, // Offset 24..25 (1 byte)
    /// Its place among the instructions for this allergy, 1 first; 0 = no instruction.
    pub step: u8, // Offset 25..26 (1 byte)
    /// Unused.
    pub _pad: [u8; 6], // Offset 26..32 (6 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 32..40 (8 bytes)
    /// Unused.
    pub _pad_after_id: [u8; 24], // Offset 40..64 (24 bytes)
}

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Allergy {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Allergy64, // Offset 0..64    (64 bytes)
    /// The person it is for: the person's id.
    pub person: u64, // Offset 64..72   (8 bytes)
    /// What sets it off, a SNOMED CT substance id, such as 764146007 for penicillin; 0 with none_known.
    pub substance: u64, // Offset 72..80   (8 bytes)
    /// The server clock when it was added or last changed, ms since 1970.
    pub time: i64, // Offset 80..88   (8 bytes)
    /// The emergency medicine, a SNOMED CT product id, such as an adrenaline auto-injector; 0 = none.
    pub medicine: u64, // Offset 88..96   (8 bytes)
    /// Its dose in thousandths of unit, such as 300 for 0.3 with UNIT_MG.
    pub dose: u32, // Offset 96..100  (4 bytes)
    /// The day the emergency medicine stops working, days since 1970; 0 = none needed.
    pub expiry: i32, // Offset 100..104 (4 bytes)
    /// What happens to them, one bit each: the REACTION_ consts.
    pub reactions: u16, // Offset 104..106 (2 bytes)
    /// The training a carer needs before they are sent, one bit each: the TRAINING_ consts.
    pub training: u16, // Offset 106..108 (2 bytes)
    /// What the allergen is: one of the KIND_ consts.
    pub kind: u8, // Offset 108..109 (1 byte)
    /// How bad the reaction is: one of the SEVERITY_ consts.
    pub severity: u8, // Offset 109..110 (1 byte)
    /// 1: they were asked and have no allergy of this kind; substance is then 0.
    pub none_known: u8, // Offset 110..111 (1 byte)
    /// The unit of dose: one of the UNIT_ consts.
    pub unit: u8, // Offset 111..112 (1 byte)
    /// Who said so: one of the SOURCE_ consts.
    pub source: u8, // Offset 112..113 (1 byte)
    /// Its place among the instructions for this allergy, 1 first; 0 = no instruction.
    pub step: u8, // Offset 113..114 (1 byte)
    /// What to do: one of the ACTION_ consts.
    pub action: u8, // Offset 114..115 (1 byte)
    /// Where on the body: one of the BODY_ consts; 0 = not on the body.
    pub body: u8, // Offset 115..116 (1 byte)
    /// When to do it: one of the WHEN_ consts.
    pub when: u8, // Offset 116..117 (1 byte)
    /// Minutes, for ACTION_REPEAT_AFTER and WHEN_AFTER_MINUTES; 0 otherwise.
    pub minutes: u8, // Offset 117..118 (1 byte)
    /// Unused.
    pub _pad: [u8; 2], // Offset 118..120 (2 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 120..128 (8 bytes)
    /// Who added or last changed it.
    pub who: [u8; 32], // Offset 128..160 (32 bytes)
    /// Unused.
    pub _pad2: [u8; 32], // Offset 160..192 (32 bytes)
}

impl Allergy {
    pub const KIND_FOOD: u8 = 1;
    pub const KIND_MEDICINE: u8 = 2;
    pub const KIND_INSECT_STING: u8 = 3;
    pub const KIND_LATEX: u8 = 4;
    pub const KIND_OTHER: u8 = 5;

    pub const SEVERITY_NOT_KNOWN: u8 = 0;
    pub const SEVERITY_MILD: u8 = 1;
    pub const SEVERITY_MODERATE: u8 = 2;
    pub const SEVERITY_LIFE_THREATENING: u8 = 3;

    /// Anaphylaxis: the airway closes.
    pub const REACTION_ANAPHYLAXIS: u16 = 1;
    pub const REACTION_SWOLLEN_THROAT: u16 = 2;
    pub const REACTION_HARD_TO_BREATHE: u16 = 4;
    pub const REACTION_WHEEZE: u16 = 8;
    pub const REACTION_SWOLLEN_FACE: u16 = 16;
    pub const REACTION_RASH: u16 = 32;
    pub const REACTION_HIVES: u16 = 64;
    pub const REACTION_ITCH: u16 = 128;
    pub const REACTION_VOMITING: u16 = 256;
    pub const REACTION_DIARRHOEA: u16 = 512;
    pub const REACTION_DIZZY: u16 = 1024;
    pub const REACTION_COLLAPSE: u16 = 2048;

    pub const TRAINING_AUTO_INJECTOR: u16 = 1;
    pub const TRAINING_FIRST_AID: u16 = 2;
    pub const TRAINING_MEDICINE: u16 = 4;

    pub const UNIT_NONE: u8 = 0;
    pub const UNIT_MG: u8 = 1;
    pub const UNIT_MICROGRAM: u8 = 2;
    pub const UNIT_ML: u8 = 3;
    pub const UNIT_TABLET: u8 = 4;

    pub const SOURCE_NOT_KNOWN: u8 = 0;
    pub const SOURCE_THEM: u8 = 1;
    pub const SOURCE_FAMILY: u8 = 2;
    pub const SOURCE_GP_RECORD: u8 = 3;
    pub const SOURCE_HOSPITAL: u8 = 4;

    pub const ACTION_NONE: u8 = 0;
    pub const ACTION_STOP_EXPOSURE: u8 = 1;
    pub const ACTION_GIVE_EMERGENCY_MEDICINE: u8 = 2;
    pub const ACTION_CALL_999: u8 = 3;
    /// Tell the 999 operator it is anaphylaxis.
    pub const ACTION_SAY_ANAPHYLAXIS: u8 = 4;
    pub const ACTION_LIE_FLAT_LEGS_RAISED: u8 = 5;
    /// Sit them up when breathing is hard.
    pub const ACTION_SIT_UP: u8 = 6;
    /// Give the second emergency dose after `minutes` if no better.
    pub const ACTION_REPEAT_AFTER: u8 = 7;
    pub const ACTION_STAY_WITH_THEM: u8 = 8;
    pub const ACTION_GIVE_ANTIHISTAMINE: u8 = 9;
    pub const ACTION_CALL_NEXT_OF_KIN: u8 = 10;
    pub const ACTION_CALL_OFFICE: u8 = 11;
    pub const ACTION_RECORD: u8 = 12;
    /// Hand the used pen to the paramedics.
    pub const ACTION_GIVE_PEN_TO_PARAMEDICS: u8 = 13;

    pub const BODY_NONE: u8 = 0;
    pub const BODY_OUTER_THIGH: u8 = 1;
    pub const BODY_UPPER_ARM: u8 = 2;

    pub const WHEN_ALWAYS: u8 = 0;
    pub const WHEN_ANY_SIGN: u8 = 1;
    pub const WHEN_BREATHING_HARD: u8 = 2;
    pub const WHEN_FAINT: u8 = 3;
    pub const WHEN_UNCONSCIOUS: u8 = 4;
    pub const WHEN_AFTER_MINUTES: u8 = 5;
    pub const WHEN_MILD_ONLY: u8 = 6;
}

impl Row for Allergy {
    type First64 = Allergy64;

    /// Zeroes the first 64 bytes, then copies into them the record's fields of the same names, verbatim.
    fn materialise(&mut self) {
        self._64 = Allergy64::new_zeroed();
        self._64.id = self.id;
        self._64.person = self.person;
        self._64.substance = self.substance;
        self._64.expiry = self.expiry;
        self._64.reactions = self.reactions;
        self._64.kind = self.kind;
        self._64.severity = self.severity;
        self._64.none_known = self.none_known;
        self._64.step = self.step;
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::size_of::<Allergy>() == 192);
const _: () = assert!(std::mem::offset_of!(Allergy, _64) == 0);

impl Stored for Allergy {
    const FILE: &'static str = "allergy";
    const FRESH: bool = false;
    type Needs<'a> = ();

    fn after_open(_rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        Ok(())
    }
}
