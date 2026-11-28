use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Position64 {
    /// The person it is for: the person's id.
    pub person: u64, // Offset 0..8   (8 bytes)
    /// The first day it is done, days since 1970; 0 = from the start of care.
    pub start: i32, // Offset 8..12  (4 bytes)
    /// The last day it is done, days since 1970; 0 = until further notice.
    pub stop: i32, // Offset 12..16 (4 bytes)
    /// When in the day it is due, minutes after midnight; ignored with FREQUENCY_AS_NEEDED.
    pub minute: u16, // Offset 16..18 (2 bytes)
    /// How long the whole task takes, in minutes: the visit is booked at least this long.
    pub minutes: u16, // Offset 18..20 (2 bytes)
    /// The training every carer sent needs, one bit each: the TRAINING_ consts.
    pub training: u16, // Offset 20..22 (2 bytes)
    /// The weekdays it is done on, one bit each: the DAY_ consts.
    pub days: u8, // Offset 22..23 (1 byte)
    /// How often it is done on those days: one of the FREQUENCY_ consts.
    pub frequency: u8, // Offset 23..24 (1 byte)
    /// How many carers it takes at once: the rota never sends fewer.
    pub carers: u8, // Offset 24..25 (1 byte)
    /// Its place among the instructions for this person at this minute, 1 first.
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
pub struct Position {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Position64, // Offset 0..64    (64 bytes)
    /// The person it is for: the person's id.
    pub person: u64, // Offset 64..72   (8 bytes)
    /// The server clock when it was added or last changed, ms since 1970.
    pub time: i64, // Offset 72..80   (8 bytes)
    /// The first day it is done, days since 1970; 0 = from the start of care.
    pub start: i32, // Offset 80..84   (4 bytes)
    /// The last day it is done, days since 1970; 0 = until further notice.
    pub stop: i32, // Offset 84..88   (4 bytes)
    /// When in the day it is due, minutes after midnight; ignored with FREQUENCY_AS_NEEDED.
    pub minute: u16, // Offset 88..90   (2 bytes)
    /// How long the whole task takes, in minutes: the visit is booked at least this long.
    pub minutes: u16, // Offset 90..92   (2 bytes)
    /// The training every carer sent needs, one bit each: the TRAINING_ consts.
    pub training: u16, // Offset 92..94   (2 bytes)
    /// The weekdays it is done on, one bit each: the DAY_ consts.
    pub days: u8, // Offset 94..95   (1 byte)
    /// How often it is done on those days: one of the FREQUENCY_ consts.
    pub frequency: u8, // Offset 95..96   (1 byte)
    /// Who added or last changed it.
    pub who: [u8; 32], // Offset 96..128  (32 bytes)
    /// How many carers it takes at once: the rota never sends fewer.
    pub carers: u8, // Offset 128..129 (1 byte)
    /// Its place among the instructions for this person at this minute, 1 first.
    pub step: u8, // Offset 129..130 (1 byte)
    /// What to do: one of the ACTION_ consts.
    pub action: u8, // Offset 130..131 (1 byte)
    /// What with: one of the THING_ consts; 0 = nothing.
    pub thing: u8, // Offset 131..132 (1 byte)
    /// Where on the body: one of the BODY_ consts; 0 = not on the body.
    pub body: u8, // Offset 132..133 (1 byte)
    /// Which side: one of the SIDE_ consts.
    pub side: u8, // Offset 133..134 (1 byte)
    /// How much they do themselves: one of the SUPPORT_ consts.
    pub support: u8, // Offset 134..135 (1 byte)
    /// When: one of the WHEN_ consts.
    pub when: u8, // Offset 135..136 (1 byte)
    /// Who does it: one of the BY_ consts.
    pub by: u8, // Offset 136..137 (1 byte)
    /// How much, as the action names: minutes; 0 otherwise.
    pub amount: u8, // Offset 137..138 (1 byte)
    /// Unused.
    pub _pad: [u8; 2], // Offset 138..140 (2 bytes)
    /// The move: one of the MOVE_ consts.
    pub movement: u8, // Offset 140..141 (1 byte)
    /// Where they move from: one of the SEAT_ consts.
    pub from: u8, // Offset 141..142 (1 byte)
    /// Where they move to: one of the SEAT_ consts.
    pub to: u8, // Offset 142..143 (1 byte)
    /// How they are left lying: one of the LYING_ consts.
    pub lying: u8, // Offset 143..144 (1 byte)
    /// The worst skin at the site: one of the SKIN_ consts.
    pub skin: u8, // Offset 144..145 (1 byte)
    /// Where the skin is worst: one of the BODY_ consts.
    pub site: u8, // Offset 145..146 (1 byte)
    /// The hoist sling size: one of the SLING_ consts.
    pub sling: u8, // Offset 146..147 (1 byte)
    /// Unused.
    pub _pad2: [u8; 1], // Offset 147..148 (1 byte)
    /// The most minutes they stay where moved to before going back; 0 = no limit.
    pub max_minutes: u16, // Offset 148..150 (2 bytes)
    /// Unused.
    pub _pad3: [u8; 2], // Offset 150..152 (2 bytes)
    /// The equipment to use, one bit each: the EQUIPMENT_ consts.
    pub equipment: u64, // Offset 152..160 (8 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 160..168 (8 bytes)
    /// Unused.
    pub _pad4_after_id: [u8; 24], // Offset 168..192 (24 bytes)
}

impl Position {
    pub const MOVE_REPOSITION_IN_BED: u8 = 1;
    pub const MOVE_ROLL: u8 = 2;
    pub const MOVE_SIT_UP_IN_BED: u8 = 3;
    pub const MOVE_SIT_ON_BED_EDGE: u8 = 4;
    pub const MOVE_STAND: u8 = 5;
    pub const MOVE_TRANSFER: u8 = 6;
    pub const MOVE_HOIST: u8 = 7;
    pub const MOVE_WALK: u8 = 8;

    pub const SEAT_NONE: u8 = 0;
    pub const SEAT_BED: u8 = 1;
    pub const SEAT_ARMCHAIR: u8 = 2;
    pub const SEAT_WHEELCHAIR: u8 = 3;
    pub const SEAT_COMMODE: u8 = 4;
    pub const SEAT_TOILET: u8 = 5;
    pub const SEAT_SHOWER_CHAIR: u8 = 6;
    pub const SEAT_STANDING: u8 = 7;

    pub const LYING_NOT_LYING: u8 = 0;
    pub const LYING_LEFT_SIDE: u8 = 1;
    pub const LYING_RIGHT_SIDE: u8 = 2;
    pub const LYING_BACK: u8 = 3;
    pub const LYING_SEMI_UPRIGHT: u8 = 4;

    pub const SKIN_NOT_KNOWN: u8 = 0;
    pub const SKIN_INTACT: u8 = 1;
    /// Red skin that stays red when pressed.
    pub const SKIN_CATEGORY_1: u8 = 2;
    /// Broken skin or a blister.
    pub const SKIN_CATEGORY_2: u8 = 3;
    /// A wound through the skin to the fat.
    pub const SKIN_CATEGORY_3: u8 = 4;
    /// A wound to muscle or bone.
    pub const SKIN_CATEGORY_4: u8 = 5;
    /// A wound whose depth cannot be seen.
    pub const SKIN_UNSTAGEABLE: u8 = 6;
    /// Purple or maroon skin over damage underneath.
    pub const SKIN_DEEP_TISSUE: u8 = 7;
    /// Red and sore, not yet graded.
    pub const SKIN_RED_AREA: u8 = 8;

    pub const SLING_NONE: u8 = 0;
    pub const SLING_SMALL: u8 = 1;
    pub const SLING_MEDIUM: u8 = 2;
    pub const SLING_LARGE: u8 = 3;
    pub const SLING_EXTRA_LARGE: u8 = 4;

    pub const EQUIPMENT_HOIST: u64 = 1;
    pub const EQUIPMENT_SLING: u64 = 1 << 1;
    pub const EQUIPMENT_SLIDE_SHEET: u64 = 1 << 2;
    pub const EQUIPMENT_PILLOWS: u64 = 1 << 3;
    pub const EQUIPMENT_WEDGE: u64 = 1 << 4;
    pub const EQUIPMENT_AIR_MATTRESS: u64 = 1 << 5;
    pub const EQUIPMENT_PROFILING_BED: u64 = 1 << 6;
    pub const EQUIPMENT_BED_RAILS: u64 = 1 << 7;
    pub const EQUIPMENT_TRANSFER_BOARD: u64 = 1 << 8;
    pub const EQUIPMENT_STANDING_AID: u64 = 1 << 9;
    pub const EQUIPMENT_TURNTABLE: u64 = 1 << 10;
    pub const EQUIPMENT_WHEELCHAIR: u64 = 1 << 11;
    pub const EQUIPMENT_WALKING_FRAME: u64 = 1 << 12;
    pub const EQUIPMENT_WALKING_STICK: u64 = 1 << 13;
    pub const EQUIPMENT_CRUTCH: u64 = 1 << 14;
    pub const EQUIPMENT_COMMODE: u64 = 1 << 15;
    pub const EQUIPMENT_PRESSURE_CUSHION: u64 = 1 << 16;
    pub const EQUIPMENT_HEEL_PROTECTORS: u64 = 1 << 17;
    pub const EQUIPMENT_GAIT_BELT: u64 = 1 << 18;

    pub const DAY_MONDAY: u8 = 1;
    pub const DAY_TUESDAY: u8 = 2;
    pub const DAY_WEDNESDAY: u8 = 4;
    pub const DAY_THURSDAY: u8 = 8;
    pub const DAY_FRIDAY: u8 = 16;
    pub const DAY_SATURDAY: u8 = 32;
    pub const DAY_SUNDAY: u8 = 64;
    pub const DAY_EVERY_DAY: u8 = 127;

    /// Every week on each of its days: daily when its days are DAY_EVERY_DAY.
    pub const FREQUENCY_WEEKLY: u8 = 1;
    /// Every other week on each of its days, counted from its start.
    pub const FREQUENCY_FORTNIGHTLY: u8 = 2;
    /// Once a month, on the first of its days in the month.
    pub const FREQUENCY_MONTHLY: u8 = 3;
    /// Once every three months, on the first of its days in the month, counted from its start.
    pub const FREQUENCY_QUARTERLY: u8 = 4;
    /// On each of its days the rota sends a carer at its minute.
    pub const FREQUENCY_ROTA_DAYS: u8 = 5;
    /// Only when needed, at any visit.
    pub const FREQUENCY_AS_NEEDED: u8 = 6;

    pub const TRAINING_PERSONAL_CARE: u16 = 1;
    pub const TRAINING_MEDICINE: u16 = 2;
    pub const TRAINING_MOVING_AND_HANDLING: u16 = 4;
    pub const TRAINING_HOIST: u16 = 8;
    pub const TRAINING_CATHETER: u16 = 16;
    pub const TRAINING_TUBE_FEEDING: u16 = 32;
    pub const TRAINING_SWALLOWING: u16 = 64;
    pub const TRAINING_EPILEPSY: u16 = 128;
    pub const TRAINING_DIABETES: u16 = 256;
    pub const TRAINING_PRESSURE_CARE: u16 = 512;
    pub const TRAINING_DEMENTIA: u16 = 1024;
    pub const TRAINING_END_OF_LIFE: u16 = 2048;
    pub const TRAINING_OXYGEN: u16 = 4096;
    pub const TRAINING_BEHAVIOUR: u16 = 8192;
    pub const TRAINING_FOOD_HYGIENE: u16 = 16384;
    pub const TRAINING_AUTO_INJECTOR: u16 = 32768;

    /// The row's by says who does it.
    pub const SUPPORT_AS_WRITTEN: u8 = 0;
    /// They do it themselves.
    pub const SUPPORT_INDEPENDENT: u8 = 1;
    /// They do it when reminded.
    pub const SUPPORT_PROMPT: u8 = 2;
    /// They do it with the carer standing by.
    pub const SUPPORT_SUPERVISE: u8 = 3;
    /// They do part, the carer the rest.
    pub const SUPPORT_ASSIST: u8 = 4;
    /// The carer does it for them.
    pub const SUPPORT_FULL: u8 = 5;

    pub const BY_CARER: u8 = 0;
    pub const BY_THEM: u8 = 1;
    pub const BY_TOGETHER: u8 = 2;
    pub const BY_FAMILY: u8 = 3;
    pub const BY_NURSE: u8 = 4;
    pub const BY_OFFICE: u8 = 5;

    pub const SIDE_NONE: u8 = 0;
    pub const SIDE_LEFT: u8 = 1;
    pub const SIDE_RIGHT: u8 = 2;
    pub const SIDE_BOTH: u8 = 3;

    /// Get everything needed ready before starting, change of clothes included.
    pub const ACTION_GET_READY: u8 = 1;
    /// Ask them, and follow what they say.
    pub const ACTION_ASK_THEM: u8 = 2;
    /// Ask the family member at home.
    pub const ACTION_ASK_FAMILY: u8 = 3;
    /// Let them choose.
    pub const ACTION_OFFER_CHOICE: u8 = 4;
    /// Remind them.
    pub const ACTION_PROMPT: u8 = 5;
    /// Encourage them.
    pub const ACTION_ENCOURAGE: u8 = 6;
    /// Reassure them.
    pub const ACTION_REASSURE: u8 = 7;
    /// Write it down in their records.
    pub const ACTION_RECORD: u8 = 8;
    /// Write down that it was not done, and why.
    pub const ACTION_RECORD_NOT_DONE: u8 = 9;
    /// Tell the office at once.
    pub const ACTION_REPORT_TO_OFFICE: u8 = 10;
    /// Tell the nurse.
    pub const ACTION_REPORT_TO_NURSE: u8 = 11;
    /// Leave them comfortable.
    pub const ACTION_LEAVE_COMFORTABLE: u8 = 12;
    /// Leave the thing within their reach.
    pub const ACTION_LEAVE_WITHIN_REACH: u8 = 13;
    /// Tidy up and put things back.
    pub const ACTION_TIDY_UP: u8 = 14;
    /// Bag used pads, wipes and gloves and put them in the outside bin.
    pub const ACTION_DISPOSE_WASTE: u8 = 15;
    pub const ACTION_ROLL_TOWARDS_CARER: u8 = 16;
    pub const ACTION_SUPPORT_WITH_PILLOWS: u8 = 17;
    pub const ACTION_APPLY_BARRIER_CREAM: u8 = 18;
    /// Peel the bed mat off slowly where it sticks to sore skin.
    pub const ACTION_REMOVE_BED_MAT_GENTLY: u8 = 19;
    pub const ACTION_SUPPORT_UNDER_ARMPITS: u8 = 20;
    pub const ACTION_COUNT_THEN_MOVE: u8 = 21;
    pub const ACTION_CHECK_SKIN: u8 = 22;
    pub const ACTION_MAKE_COMFORTABLE: u8 = 23;
    /// Move them back after amount minutes.
    pub const ACTION_RETURN_AFTER: u8 = 24;
    pub const ACTION_CHECK_SLING: u8 = 25;
    pub const ACTION_BRAKES_ON: u8 = 26;
    /// Let them hold on with their strong hand.
    pub const ACTION_LET_THEM_HOLD: u8 = 27;
    pub const ACTION_FOLLOW_HANDLING_PLAN: u8 = 28;

    pub const THING_NONE: u8 = 0;
    pub const THING_PILLOW: u8 = 1;
    pub const THING_BARRIER_CREAM: u8 = 2;
    pub const THING_BED_MAT: u8 = 3;
    pub const THING_SLIDE_SHEET: u8 = 4;
    pub const THING_HOIST: u8 = 5;
    pub const THING_SLING: u8 = 6;
    pub const THING_WHEELCHAIR: u8 = 7;
    pub const THING_COMMODE: u8 = 8;
    pub const THING_WALKING_STICK: u8 = 9;
    pub const THING_CRUTCH: u8 = 10;
    pub const THING_FRAME: u8 = 11;
    pub const THING_GRAB_RAIL: u8 = 12;
    pub const THING_FURNITURE: u8 = 13;

    pub const BODY_NONE: u8 = 0;
    pub const BODY_FACE: u8 = 1;
    pub const BODY_HAIR: u8 = 2;
    pub const BODY_MOUTH: u8 = 3;
    pub const BODY_NECK: u8 = 4;
    pub const BODY_ARMS: u8 = 5;
    pub const BODY_ARMPITS: u8 = 6;
    pub const BODY_HANDS: u8 = 7;
    pub const BODY_CHEST: u8 = 8;
    pub const BODY_FRONT: u8 = 9;
    pub const BODY_BACK: u8 = 10;
    pub const BODY_ABDOMEN: u8 = 11;
    pub const BODY_PRIVATE_AREA: u8 = 12;
    pub const BODY_BUTTOCKS: u8 = 13;
    pub const BODY_SACRUM: u8 = 14;
    pub const BODY_COCCYX: u8 = 15;
    pub const BODY_HIPS: u8 = 16;
    pub const BODY_LEGS: u8 = 17;
    pub const BODY_KNEES: u8 = 18;
    pub const BODY_FEET: u8 = 19;
    pub const BODY_HEELS: u8 = 20;
    pub const BODY_SKIN_FOLDS: u8 = 21;
    pub const BODY_PRESSURE_AREAS: u8 = 22;
    pub const BODY_WHOLE_BODY: u8 = 23;

    pub const WHEN_ALWAYS: u8 = 0;
    pub const WHEN_BEFORE_START: u8 = 1;
    pub const WHEN_AT_END: u8 = 2;
    pub const WHEN_IF_UNSURE: u8 = 3;
    pub const WHEN_IF_ITEM_MISSING: u8 = 4;
    /// They cannot help or take part.
    pub const WHEN_IF_UNABLE: u8 = 5;
    pub const WHEN_IF_REFUSES: u8 = 6;
    pub const WHEN_GOOD_DAY: u8 = 7;
    pub const WHEN_BAD_DAY: u8 = 8;
    pub const WHEN_LOW_ENERGY: u8 = 9;
    pub const WHEN_IF_NOT_DONE: u8 = 10;
    pub const WHEN_BEFORE_FEED: u8 = 11;
    pub const WHEN_AFTER_WASH: u8 = 12;
    pub const WHEN_SKIN_RED: u8 = 13;
}

impl Row for Position {
    type First64 = Position64;

    /// Zeroes the first 64 bytes, then copies into them the record's fields of the same names, verbatim.
    fn materialise(&mut self) {
        self._64 = Position64::new_zeroed();
        self._64.id = self.id;
        self._64.person = self.person;
        self._64.start = self.start;
        self._64.stop = self.stop;
        self._64.minute = self.minute;
        self._64.minutes = self.minutes;
        self._64.training = self.training;
        self._64.days = self.days;
        self._64.frequency = self.frequency;
        self._64.carers = self.carers;
        self._64.step = self.step;
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::size_of::<Position>() == 192);
const _: () = assert!(std::mem::offset_of!(Position, _64) == 0);

impl Stored for Position {
    const FILE: &'static str = "position";
    const FRESH: bool = false;
    type Needs<'a> = ();

    fn after_open(_rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        Ok(())
    }
}
