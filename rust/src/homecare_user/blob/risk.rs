use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Risk64 {
    /// The person it is for: the person's id.
    pub person: u64, // Offset 0..8   (8 bytes)
    /// The day it was last looked at, days since 1970.
    pub reviewed: i32, // Offset 8..12  (4 bytes)
    /// What could go wrong: one of the HAZARD_ consts.
    pub hazard: u16, // Offset 12..14 (2 bytes)
    /// How likely it is with the measures in place, 1 (rare) to 5 (almost certain).
    pub likelihood: u8, // Offset 14..15 (1 byte)
    /// How bad it would be, 1 (little harm) to 5 (death).
    pub impact: u8, // Offset 15..16 (1 byte)
    /// The screening tool's score; 0 with TOOL_NONE.
    pub score: u16, // Offset 16..18 (2 bytes)
    /// The screening tool it was scored with: one of the TOOL_ consts.
    pub tool: u8, // Offset 18..19 (1 byte)
    /// Its place among the measures for this risk, 1 first.
    pub step: u8, // Offset 19..20 (1 byte)
    /// Unused.
    pub _pad: [u8; 4], // Offset 20..24 (4 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 24..32 (8 bytes)
    /// Unused.
    pub _pad_after_id: [u8; 32], // Offset 32..64 (32 bytes)
}

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Risk {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Risk64, // Offset 0..64    (64 bytes)
    /// The person it is for: the person's id.
    pub person: u64, // Offset 64..72   (8 bytes)
    /// The server clock when it was added or last changed, ms since 1970.
    pub time: i64, // Offset 72..80   (8 bytes)
    /// The day it was last looked at, days since 1970.
    pub reviewed: i32, // Offset 80..84   (4 bytes)
    /// What could go wrong: one of the HAZARD_ consts.
    pub hazard: u16, // Offset 84..86   (2 bytes)
    /// How likely it is with the measures in place, 1 (rare) to 5 (almost certain).
    pub likelihood: u8, // Offset 86..87   (1 byte)
    /// How bad it would be, 1 (little harm) to 5 (death).
    pub impact: u8, // Offset 87..88   (1 byte)
    /// The screening tool's score; 0 with TOOL_NONE.
    pub score: u16, // Offset 88..90   (2 bytes)
    /// How many days until it must be looked at again.
    pub review_days: u16, // Offset 90..92   (2 bytes)
    /// The screening tool it was scored with: one of the TOOL_ consts.
    pub tool: u8, // Offset 92..93   (1 byte)
    /// Its place among the measures for this risk, 1 first.
    pub step: u8, // Offset 93..94   (1 byte)
    /// What to do: one of the ACTION_ consts.
    pub action: u8, // Offset 94..95   (1 byte)
    /// When: one of the WHEN_ consts.
    pub when: u8, // Offset 95..96   (1 byte)
    /// Who added or last changed it.
    pub who: [u8; 32], // Offset 96..128  (32 bytes)
    /// Who does it: one of the BY_ consts.
    pub by: u8, // Offset 128..129 (1 byte)
    /// Unused.
    pub _pad: [u8; 7], // Offset 129..136 (7 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 136..144 (8 bytes)
    /// Unused.
    pub _pad_after_id: [u8; 48], // Offset 144..192 (48 bytes)
}

impl Risk {
    pub const HAZARD_FALLS: u16 = 1;
    pub const HAZARD_CHOKING: u16 = 2;
    pub const HAZARD_PRESSURE_SORES: u16 = 3;
    pub const HAZARD_SKIN_TEARS: u16 = 4;
    pub const HAZARD_SEIZURES: u16 = 5;
    pub const HAZARD_LOW_BLOOD_SUGAR: u16 = 6;
    pub const HAZARD_HIGH_BLOOD_SUGAR: u16 = 7;
    pub const HAZARD_INFECTION: u16 = 8;
    pub const HAZARD_DEHYDRATION: u16 = 9;
    pub const HAZARD_MALNUTRITION: u16 = 10;
    pub const HAZARD_CONSTIPATION: u16 = 11;
    pub const HAZARD_CATHETER_BLOCKED: u16 = 12;
    pub const HAZARD_TUBE_BLOCKED_OR_OUT: u16 = 13;
    pub const HAZARD_MEDICINE_MISSED: u16 = 14;
    pub const HAZARD_SELF_NEGLECT: u16 = 15;
    pub const HAZARD_WANDERING: u16 = 16;
    pub const HAZARD_FIRE: u16 = 17;
    pub const HAZARD_OXYGEN_FIRE: u16 = 18;
    pub const HAZARD_BURNS_AND_SCALDS: u16 = 19;
    pub const HAZARD_KNIVES: u16 = 20;
    /// Too trusting of strangers: may be taken advantage of.
    pub const HAZARD_EXPLOITATION: u16 = 21;
    pub const HAZARD_ABUSE: u16 = 22;
    pub const HAZARD_AGGRESSION: u16 = 23;
    pub const HAZARD_SELF_HARM: u16 = 24;
    pub const HAZARD_SUICIDE: u16 = 25;
    pub const HAZARD_ALCOHOL_OR_DRUGS: u16 = 26;
    pub const HAZARD_MOVING_AND_HANDLING: u16 = 27;
    pub const HAZARD_HOME_HAZARDS: u16 = 28;
    pub const HAZARD_PETS: u16 = 29;
    pub const HAZARD_LONE_WORKING: u16 = 30;
    pub const HAZARD_ISOLATION: u16 = 31;
    pub const HAZARD_COLD_HOME: u16 = 32;
    /// Taking their own medicine wrongly.
    pub const HAZARD_MEDICINE_SELF_ADMINISTRATION: u16 = 33;

    pub const TOOL_NONE: u8 = 0;
    /// Malnutrition Universal Screening Tool, 0 to 6.
    pub const TOOL_MUST: u8 = 1;
    /// Waterlow pressure ulcer score.
    pub const TOOL_WATERLOW: u8 = 2;
    /// Braden pressure ulcer scale.
    pub const TOOL_BRADEN: u8 = 3;
    /// Falls Risk Assessment Tool.
    pub const TOOL_FRAT: u8 = 4;
    /// The provider's own scoring.
    pub const TOOL_OWN: u8 = 5;

    pub const ACTION_STAY_WITHIN_ARMS_REACH: u8 = 1;
    pub const ACTION_STAND_BY: u8 = 2;
    pub const ACTION_KEEP_FLOOR_CLEAR: u8 = 3;
    pub const ACTION_AID_WITHIN_REACH: u8 = 4;
    pub const ACTION_PENDANT_ON: u8 = 5;
    pub const ACTION_LEAVE_COMFORTABLE: u8 = 6;
    pub const ACTION_THINGS_WITHIN_REACH: u8 = 7;
    pub const ACTION_REPOSITION: u8 = 8;
    pub const ACTION_CHECK_SKIN: u8 = 9;
    pub const ACTION_OFFER_DRINK: u8 = 10;
    pub const ACTION_RECORD_FOOD_AND_DRINK: u8 = 11;
    pub const ACTION_CHECK_BLOOD_SUGAR: u8 = 12;
    pub const ACTION_GIVE_SUGARY_DRINK: u8 = 13;
    pub const ACTION_WATCH_FOR_SEIZURE: u8 = 14;
    pub const ACTION_TIME_SEIZURE: u8 = 15;
    pub const ACTION_RECOVERY_POSITION: u8 = 16;
    pub const ACTION_SUPERVISE_COOKING: u8 = 17;
    pub const ACTION_SUPERVISE_KNIVES: u8 = 18;
    pub const ACTION_SUPERVISE_HOT_THINGS: u8 = 19;
    pub const ACTION_DISTRACT: u8 = 20;
    pub const ACTION_REASSURE: u8 = 21;
    pub const ACTION_REMOVE_TRIGGER: u8 = 22;
    pub const ACTION_KEEP_ATMOSPHERE_CALM: u8 = 23;
    pub const ACTION_GO_OUT_WITH_THEM: u8 = 24;
    pub const ACTION_WATCH_STRANGERS: u8 = 25;
    pub const ACTION_NO_SMOKING_NEAR_OXYGEN: u8 = 26;
    pub const ACTION_CHECK_SMOKE_ALARM: u8 = 27;
    pub const ACTION_CHECK_DOORS_LOCKED: u8 = 28;
    pub const ACTION_CHECK_HEATING: u8 = 29;
    pub const ACTION_FOLLOW_HANDLING_PLAN: u8 = 30;
    pub const ACTION_TWO_CARERS: u8 = 31;
    pub const ACTION_REPORT_TO_OFFICE: u8 = 32;
    pub const ACTION_REPORT_TO_GP: u8 = 33;
    pub const ACTION_CALL_999: u8 = 34;
    pub const ACTION_RECORD: u8 = 35;
    pub const ACTION_SAFEGUARDING_REFERRAL: u8 = 36;

    pub const WHEN_ALWAYS: u8 = 0;
    pub const WHEN_EVERY_VISIT: u8 = 1;
    pub const WHEN_COOKING: u8 = 2;
    pub const WHEN_OUT: u8 = 3;
    pub const WHEN_MOVING: u8 = 4;
    pub const WHEN_WASHING: u8 = 5;
    pub const WHEN_EATING: u8 = 6;
    pub const WHEN_AGITATED: u8 = 7;
    pub const WHEN_SIGNS_SEEN: u8 = 8;
    pub const WHEN_LEAVING: u8 = 9;
    pub const WHEN_NIGHT: u8 = 10;
    /// A seizure lasts over five minutes, or another follows.
    pub const WHEN_SEIZURE_LONG: u8 = 11;

    pub const BY_CARER: u8 = 0;
    pub const BY_THEM: u8 = 1;
    pub const BY_FAMILY: u8 = 2;
    pub const BY_NURSE: u8 = 3;
    pub const BY_OFFICE: u8 = 4;
}

impl Row for Risk {
    type First64 = Risk64;

    /// Zeroes the first 64 bytes, then copies into them the record's fields of the same names, verbatim.
    fn materialise(&mut self) {
        self._64 = Risk64::new_zeroed();
        self._64.id = self.id;
        self._64.person = self.person;
        self._64.reviewed = self.reviewed;
        self._64.hazard = self.hazard;
        self._64.likelihood = self.likelihood;
        self._64.impact = self.impact;
        self._64.score = self.score;
        self._64.tool = self.tool;
        self._64.step = self.step;
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::size_of::<Risk>() == 192);
const _: () = assert!(std::mem::offset_of!(Risk, _64) == 0);

impl Stored for Risk {
    const FILE: &'static str = "risk";
    const FRESH: bool = false;
    type Needs<'a> = ();

    fn after_open(_rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        Ok(())
    }
}
