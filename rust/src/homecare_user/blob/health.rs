use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Health64 {
    /// The person it is for: the person's id.
    pub person: u64, // Offset 0..8   (8 bytes)
    /// The server clock when it was added or last changed, ms since 1970.
    pub time: i64, // Offset 8..16  (8 bytes)
    /// Their weight in grams; 0 = not weighed.
    pub weight_grams: u32, // Offset 16..20 (4 bytes)
    /// The other teams who see them, one bit each: the TEAM_ consts.
    pub teams: u32, // Offset 20..24 (4 bytes)
    /// Their height in millimetres; 0 = not measured.
    pub height_mm: u16, // Offset 24..26 (2 bytes)
    /// The diets they must keep to, one bit each: the SPECIAL_ consts.
    pub special_diet: u16, // Offset 26..28 (2 bytes)
    /// What they eat: one of the DIET_ consts.
    pub diet: u8, // Offset 28..29 (1 byte)
    /// 1: nothing at all by mouth, not even a sip.
    pub nil_by_mouth: u8, // Offset 29..30 (1 byte)
    /// 1: they have a catheter.
    pub catheter: u8, // Offset 30..31 (1 byte)
    /// 1: they are on oxygen: no smoking or naked flames near them.
    pub oxygen: u8, // Offset 31..32 (1 byte)
    /// 1: they smoke.
    pub smoker: u8, // Offset 32..33 (1 byte)
    /// 1: they are fed through a tube into the stomach.
    pub tube_fed: u8, // Offset 33..34 (1 byte)
    /// Unused.
    pub _pad: [u8; 6], // Offset 34..40 (6 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 40..48 (8 bytes)
    /// Unused.
    pub _pad_after_id: [u8; 16], // Offset 48..64 (16 bytes)
}

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Health {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Health64, // Offset 0..64    (64 bytes)
    /// The person it is for: the person's id.
    pub person: u64, // Offset 64..72   (8 bytes)
    /// The server clock when it was added or last changed, ms since 1970.
    pub time: i64, // Offset 72..80   (8 bytes)
    /// Their weight in grams; 0 = not weighed.
    pub weight_grams: u32, // Offset 80..84   (4 bytes)
    /// The other teams who see them, one bit each: the TEAM_ consts.
    pub teams: u32, // Offset 84..88   (4 bytes)
    /// Their height in millimetres; 0 = not measured.
    pub height_mm: u16, // Offset 88..90   (2 bytes)
    /// The diets they must keep to, one bit each: the SPECIAL_ consts.
    pub special_diet: u16, // Offset 90..92   (2 bytes)
    /// What they eat: one of the DIET_ consts.
    pub diet: u8, // Offset 92..93   (1 byte)
    /// 1: nothing at all by mouth, not even a sip.
    pub nil_by_mouth: u8, // Offset 93..94   (1 byte)
    /// 1: they have a catheter.
    pub catheter: u8, // Offset 94..95   (1 byte)
    /// 1: they are on oxygen: no smoking or naked flames near them.
    pub oxygen: u8, // Offset 95..96   (1 byte)
    /// 1: they smoke.
    pub smoker: u8, // Offset 96..97   (1 byte)
    /// 1: they are fed through a tube into the stomach.
    pub tube_fed: u8, // Offset 97..98   (1 byte)
    /// Unused.
    pub _pad: [u8; 6], // Offset 98..104 (6 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 104..112 (8 bytes)
    /// Unused.
    pub _pad_after_id: [u8; 16], // Offset 112..128 (16 bytes)
    /// Who added or last changed it.
    pub who: [u8; 32], // Offset 128..160 (32 bytes)
    /// Unused.
    pub _pad2: [u8; 32], // Offset 160..192 (32 bytes)
}

impl Health {
    pub const DIET_ANYTHING: u8 = 0;
    pub const DIET_VEGETARIAN: u8 = 1;
    pub const DIET_VEGAN: u8 = 2;
    pub const DIET_PESCATARIAN: u8 = 3;
    pub const DIET_HALAL: u8 = 4;
    pub const DIET_KOSHER: u8 = 5;
    pub const DIET_NO_PORK: u8 = 6;
    pub const DIET_NO_BEEF: u8 = 7;

    pub const SPECIAL_DIABETIC: u16 = 1;
    pub const SPECIAL_LOW_SALT: u16 = 2;
    pub const SPECIAL_LOW_FAT: u16 = 4;
    pub const SPECIAL_GLUTEN_FREE: u16 = 8;
    pub const SPECIAL_LACTOSE_FREE: u16 = 16;
    pub const SPECIAL_HIGH_CALORIE: u16 = 32;
    pub const SPECIAL_HIGH_PROTEIN: u16 = 64;
    pub const SPECIAL_KIDNEY: u16 = 128;
    pub const SPECIAL_LOW_POTASSIUM: u16 = 256;
    pub const SPECIAL_FLUID_LIMIT: u16 = 512;
    pub const SPECIAL_HIGH_FIBRE: u16 = 1024;
    /// Food and drink changed in texture so they swallow safely.
    pub const SPECIAL_TEXTURE: u16 = 2048;

    /// The NHS Continuing Healthcare team.
    pub const TEAM_CONTINUING_CARE: u32 = 1;
    pub const TEAM_HOSPICE: u32 = 2;
    pub const TEAM_PALLIATIVE: u32 = 4;
    pub const TEAM_DISTRICT_NURSE: u32 = 8;
    pub const TEAM_DIABETES_NURSE: u32 = 16;
    pub const TEAM_SOCIAL_WORKER: u32 = 32;
    pub const TEAM_OCCUPATIONAL_THERAPY: u32 = 64;
    pub const TEAM_PHYSIOTHERAPY: u32 = 128;
    pub const TEAM_SPEECH_THERAPY: u32 = 256;
    pub const TEAM_DIETITIAN: u32 = 512;
    pub const TEAM_MENTAL_HEALTH: u32 = 1024;
    pub const TEAM_CONTINENCE: u32 = 2048;
    pub const TEAM_TISSUE_VIABILITY: u32 = 4096;
    pub const TEAM_LEARNING_DISABILITY: u32 = 8192;
    pub const TEAM_PODIATRY: u32 = 16384;
    pub const TEAM_RESPIRATORY: u32 = 32768;
    pub const TEAM_HEART_FAILURE: u32 = 65536;
    pub const TEAM_DEMENTIA: u32 = 131072;
    pub const TEAM_SUBSTANCE_MISUSE: u32 = 262144;
}

impl Row for Health {
    type First64 = Health64;

    /// Zeroes the first 64 bytes, then copies into them the record's fields of the same names, verbatim.
    fn materialise(&mut self) {
        self._64 = Health64::new_zeroed();
        self._64.id = self.id;
        self._64.person = self.person;
        self._64.time = self.time;
        self._64.weight_grams = self.weight_grams;
        self._64.teams = self.teams;
        self._64.height_mm = self.height_mm;
        self._64.special_diet = self.special_diet;
        self._64.diet = self.diet;
        self._64.nil_by_mouth = self.nil_by_mouth;
        self._64.catheter = self.catheter;
        self._64.oxygen = self.oxygen;
        self._64.smoker = self.smoker;
        self._64.tube_fed = self.tube_fed;
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::size_of::<Health>() == 192);
const _: () = assert!(std::mem::offset_of!(Health, _64) == 0);

impl Stored for Health {
    const FILE: &'static str = "health";
    const FRESH: bool = false;
    type Needs<'a> = ();

    fn after_open(_rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        Ok(())
    }
}
