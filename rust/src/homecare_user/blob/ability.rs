use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Ability64 {
    /// The person it is for: the person's id.
    pub person: u64, // Offset 0..8   (8 bytes)
    /// The aids they use for it, one bit each: the AID_ consts.
    pub aids: u64, // Offset 8..16  (8 bytes)
    /// What part of life: one of the AREA_ consts.
    pub area: u8, // Offset 16..17 (1 byte)
    /// How much help they need: one of the LEVEL_ consts.
    pub level: u8, // Offset 17..18 (1 byte)
    /// How it changes: one of the VARIES_ consts.
    pub varies: u8, // Offset 18..19 (1 byte)
    /// The side that is weaker or worse: one of the SIDE_ consts.
    pub side: u8, // Offset 19..20 (1 byte)
    /// Unused.
    pub _pad: [u8; 4], // Offset 20..24 (4 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 24..32 (8 bytes)
    /// Unused.
    pub _pad_after_id: [u8; 32], // Offset 32..64 (32 bytes)
}

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Ability {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Ability64, // Offset 0..64   (64 bytes)
    /// The person it is for: the person's id.
    pub person: u64, // Offset 64..72  (8 bytes)
    /// The aids they use for it, one bit each: the AID_ consts.
    pub aids: u64, // Offset 72..80  (8 bytes)
    /// The server clock when it was added or last changed, ms since 1970.
    pub time: i64, // Offset 80..88  (8 bytes)
    /// What part of life: one of the AREA_ consts.
    pub area: u8, // Offset 88..89  (1 byte)
    /// How much help they need: one of the LEVEL_ consts.
    pub level: u8, // Offset 89..90  (1 byte)
    /// How it changes: one of the VARIES_ consts.
    pub varies: u8, // Offset 90..91  (1 byte)
    /// The side that is weaker or worse: one of the SIDE_ consts.
    pub side: u8, // Offset 91..92  (1 byte)
    /// Unused.
    pub _pad: [u8; 4], // Offset 92..96  (4 bytes)
    /// Who added or last changed it.
    pub who: [u8; 32], // Offset 96..128 (32 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 128..136 (8 bytes)
}

impl Ability {
    pub const AREA_SIGHT: u8 = 1;
    pub const AREA_HEARING: u8 = 2;
    pub const AREA_SPEECH: u8 = 3;
    pub const AREA_UNDERSTANDING: u8 = 4;
    pub const AREA_MEMORY: u8 = 5;
    pub const AREA_WASHING: u8 = 6;
    pub const AREA_DRESSING: u8 = 7;
    pub const AREA_TEETH: u8 = 8;
    pub const AREA_SHAVING: u8 = 9;
    pub const AREA_HAIR: u8 = 10;
    pub const AREA_TOILETING: u8 = 11;
    pub const AREA_BLADDER: u8 = 12;
    pub const AREA_BOWEL: u8 = 13;
    pub const AREA_SKIN: u8 = 14;
    pub const AREA_SWALLOWING: u8 = 15;
    pub const AREA_EATING: u8 = 16;
    pub const AREA_DRINKING: u8 = 17;
    pub const AREA_COOKING: u8 = 18;
    pub const AREA_WALKING: u8 = 19;
    pub const AREA_STANDING: u8 = 20;
    pub const AREA_TRANSFERS: u8 = 21;
    pub const AREA_MOVING_IN_BED: u8 = 22;
    pub const AREA_STAIRS: u8 = 23;
    pub const AREA_GRIP: u8 = 24;
    pub const AREA_MEDICINE: u8 = 25;
    pub const AREA_HOUSEWORK: u8 = 26;
    pub const AREA_SHOPPING: u8 = 27;
    pub const AREA_MONEY: u8 = 28;
    pub const AREA_GOING_OUT: u8 = 29;
    pub const AREA_PHONE: u8 = 30;
    pub const AREA_BREATHING: u8 = 31;
    pub const AREA_SLEEP: u8 = 32;
    pub const AREA_MOOD: u8 = 33;
    pub const AREA_DANGER_AWARENESS: u8 = 34;

    pub const LEVEL_NOT_KNOWN: u8 = 0;
    pub const LEVEL_INDEPENDENT: u8 = 1;
    /// They do it when reminded.
    pub const LEVEL_PROMPT: u8 = 2;
    /// They do it with someone standing by.
    pub const LEVEL_SUPERVISE: u8 = 3;
    pub const LEVEL_HELP_OF_ONE: u8 = 4;
    pub const LEVEL_HELP_OF_TWO: u8 = 5;
    /// Someone does it for them.
    pub const LEVEL_UNABLE: u8 = 6;

    pub const VARIES_STEADY: u8 = 0;
    pub const VARIES_GOOD_AND_BAD_DAYS: u8 = 1;
    pub const VARIES_WORSE_MORNINGS: u8 = 2;
    pub const VARIES_WORSE_EVENINGS: u8 = 3;
    pub const VARIES_WORSE_WHEN_TIRED: u8 = 4;
    pub const VARIES_GETTING_WORSE: u8 = 5;
    pub const VARIES_GETTING_BETTER: u8 = 6;

    pub const SIDE_NONE: u8 = 0;
    pub const SIDE_LEFT: u8 = 1;
    pub const SIDE_RIGHT: u8 = 2;
    pub const SIDE_BOTH: u8 = 3;

    pub const AID_GLASSES: u64 = 1;
    pub const AID_MAGNIFIER: u64 = 1 << 1;
    pub const AID_HEARING_AID_LEFT: u64 = 1 << 2;
    pub const AID_HEARING_AID_RIGHT: u64 = 1 << 3;
    pub const AID_COMMUNICATION_BOARD: u64 = 1 << 4;
    pub const AID_WALKING_STICK: u64 = 1 << 5;
    pub const AID_CRUTCH: u64 = 1 << 6;
    pub const AID_WALKING_FRAME: u64 = 1 << 7;
    pub const AID_ROLLATOR: u64 = 1 << 8;
    pub const AID_WHEELCHAIR: u64 = 1 << 9;
    pub const AID_HOIST: u64 = 1 << 10;
    pub const AID_STANDING_AID: u64 = 1 << 11;
    pub const AID_SLIDE_SHEET: u64 = 1 << 12;
    pub const AID_TRANSFER_BOARD: u64 = 1 << 13;
    pub const AID_PROFILING_BED: u64 = 1 << 14;
    pub const AID_AIR_MATTRESS: u64 = 1 << 15;
    pub const AID_PRESSURE_CUSHION: u64 = 1 << 16;
    pub const AID_BED_RAILS: u64 = 1 << 17;
    pub const AID_RISER_RECLINER: u64 = 1 << 18;
    pub const AID_STAIRLIFT: u64 = 1 << 19;
    pub const AID_GRAB_RAILS: u64 = 1 << 20;
    pub const AID_SHOWER_CHAIR: u64 = 1 << 21;
    pub const AID_BATH_LIFT: u64 = 1 << 22;
    pub const AID_RAISED_TOILET_SEAT: u64 = 1 << 23;
    pub const AID_COMMODE: u64 = 1 << 24;
    pub const AID_URINAL: u64 = 1 << 25;
    pub const AID_PADS: u64 = 1 << 26;
    pub const AID_BED_MATS: u64 = 1 << 27;
    pub const AID_CATHETER: u64 = 1 << 28;
    pub const AID_SHEATH: u64 = 1 << 29;
    pub const AID_STOMA: u64 = 1 << 30;
    pub const AID_FEEDING_TUBE: u64 = 1 << 31;
    pub const AID_ADAPTED_CUTLERY: u64 = 1 << 32;
    pub const AID_PENDANT_ALARM: u64 = 1 << 33;
    pub const AID_FALLS_SENSOR: u64 = 1 << 34;
    pub const AID_DOSETTE_BOX: u64 = 1 << 35;
    pub const AID_OXYGEN: u64 = 1 << 36;
    pub const AID_NEBULISER: u64 = 1 << 37;
    pub const AID_GLUCOSE_SENSOR: u64 = 1 << 38;
    pub const AID_DENTURES: u64 = 1 << 39;
    pub const AID_ELECTRIC_SHAVER: u64 = 1 << 40;
    pub const AID_REACHER: u64 = 1 << 41;
}

impl Row for Ability {
    type First64 = Ability64;

    /// Zeroes the first 64 bytes, then copies into them the record's fields of the same names, verbatim.
    fn materialise(&mut self) {
        self._64 = Ability64::new_zeroed();
        self._64.id = self.id;
        self._64.person = self.person;
        self._64.aids = self.aids;
        self._64.area = self.area;
        self._64.level = self.level;
        self._64.varies = self.varies;
        self._64.side = self.side;
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::size_of::<Ability>() == 136);
const _: () = assert!(std::mem::offset_of!(Ability, _64) == 0);

impl Stored for Ability {
    const FILE: &'static str = "ability";
    const FRESH: bool = false;
    type Needs<'a> = ();

    fn after_open(_rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        Ok(())
    }
}
