use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Task64 {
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
pub struct Task {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Task64, // Offset 0..64    (64 bytes)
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
    /// How much, as the action or when names: ml, tens of ml, minutes or days; 0 otherwise.
    pub amount: u8, // Offset 137..138 (1 byte)
    /// Unused.
    pub _pad: [u8; 2], // Offset 138..140 (2 bytes)
    /// What the task is, the same on each of its instructions: one of the KIND_ consts.
    pub kind: u8, // Offset 140..141 (1 byte)
    /// The side the signs show on: one of the SIDE_ consts.
    pub signs_side: u8, // Offset 141..142 (1 byte)
    /// Unused.
    pub _pad2: [u8; 2], // Offset 142..144 (2 bytes)
    /// The signs to watch for, one bit each: the SIGN_ consts.
    pub signs: u32, // Offset 144..148 (4 bytes)
    /// Unused.
    pub _pad3: [u8; 4], // Offset 148..152 (4 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 152..160 (8 bytes)
    /// Unused.
    pub _pad3_after_id: [u8; 32], // Offset 160..192 (32 bytes)
}

impl Task {
    pub const KIND_SHAVE: u8 = 1;
    pub const KIND_HAIR_WASH: u8 = 2;
    pub const KIND_NAIL_CARE: u8 = 3;
    pub const KIND_DRESSING: u8 = 4;
    pub const KIND_TOILETING: u8 = 5;
    pub const KIND_PAD_CHANGE: u8 = 6;
    pub const KIND_CATHETER: u8 = 7;
    pub const KIND_STOMA: u8 = 8;
    /// Feeding through a tube into the stomach.
    pub const KIND_TUBE_FEED: u8 = 9;
    pub const KIND_TUBE_SITE_CARE: u8 = 10;
    /// Changing the water in the tube's balloon.
    pub const KIND_TUBE_BALLOON_WATER: u8 = 11;
    pub const KIND_SKIN_CARE: u8 = 12;
    pub const KIND_ACTIVITY: u8 = 13;
    pub const KIND_GOING_OUT: u8 = 14;
    pub const KIND_SAFETY_WATCH: u8 = 15;
    pub const KIND_BEHAVIOUR_SUPPORT: u8 = 16;
    pub const KIND_SEIZURE_WATCH: u8 = 17;
    pub const KIND_REORDER_SUPPLIES: u8 = 18;
    pub const KIND_WASTE_DISPOSAL: u8 = 19;
    pub const KIND_COMPANIONSHIP: u8 = 20;
    pub const KIND_SHOPPING: u8 = 21;
    pub const KIND_HANDOVER: u8 = 22;
    /// A check that they are comfortable, safe and need nothing, often at night.
    pub const KIND_COMFORT_CHECK: u8 = 23;
    /// Recording each bowel movement and its type.
    pub const KIND_BOWEL_CHART: u8 = 24;
    /// Encouraging them to eat and drink enough.
    pub const KIND_ENCOURAGE_FOOD_AND_DRINK: u8 = 25;
    /// Counting the medicines left against the chart.
    pub const KIND_MEDICINE_STOCK_CHECK: u8 = 26;

    pub const SIGN_FACE_DROOPING: u32 = 1;
    pub const SIGN_SLURRED_SPEECH: u32 = 1 << 1;
    pub const SIGN_ARM_WEAK: u32 = 1 << 2;
    pub const SIGN_LEG_WEAK: u32 = 1 << 3;
    pub const SIGN_CANNOT_GRIP: u32 = 1 << 4;
    pub const SIGN_CANNOT_MOVE_LEG: u32 = 1 << 5;
    pub const SIGN_CONFUSED: u32 = 1 << 6;
    pub const SIGN_STARING: u32 = 1 << 7;
    pub const SIGN_SHAKING: u32 = 1 << 8;
    pub const SIGN_STIFF: u32 = 1 << 9;
    pub const SIGN_LOST_CONSCIOUSNESS: u32 = 1 << 10;
    pub const SIGN_WET_THEMSELVES: u32 = 1 << 11;
    pub const SIGN_BITTEN_TONGUE: u32 = 1 << 12;
    pub const SIGN_BLUE_LIPS: u32 = 1 << 13;
    pub const SIGN_BREATHLESS: u32 = 1 << 14;
    pub const SIGN_SWEATY: u32 = 1 << 15;
    pub const SIGN_SHAKY_HUNGRY: u32 = 1 << 16;
    pub const SIGN_DROWSY: u32 = 1 << 17;
    pub const SIGN_AGITATED: u32 = 1 << 18;
    pub const SIGN_WITHDRAWN: u32 = 1 << 19;
    pub const SIGN_RED_SKIN: u32 = 1 << 20;
    pub const SIGN_BROKEN_SKIN: u32 = 1 << 21;
    pub const SIGN_SWOLLEN: u32 = 1 << 22;
    pub const SIGN_OOZING: u32 = 1 << 23;
    pub const SIGN_SMELLY_URINE: u32 = 1 << 24;
    pub const SIGN_DARK_URINE: u32 = 1 << 25;
    pub const SIGN_NO_URINE: u32 = 1 << 26;
    pub const SIGN_PAIN: u32 = 1 << 27;
    pub const SIGN_HIGH_TEMPERATURE: u32 = 1 << 28;
    pub const SIGN_VOMITING: u32 = 1 << 29;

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
    pub const ACTION_SHAVE: u8 = 16;
    pub const ACTION_WASH_HAIR: u8 = 17;
    /// Mark the calendar with the day it was done.
    pub const ACTION_MARK_CALENDAR: u8 = 18;
    pub const ACTION_CUT_NAILS: u8 = 19;
    pub const ACTION_DRESS: u8 = 20;
    pub const ACTION_UNDRESS: u8 = 21;
    pub const ACTION_HELP_TO_TOILET: u8 = 22;
    pub const ACTION_REMOVE_PAD: u8 = 23;
    pub const ACTION_CLEAN_AND_DRY: u8 = 24;
    pub const ACTION_APPLY_CREAM: u8 = 25;
    pub const ACTION_FIT_PAD: u8 = 26;
    /// Empty the urine bag.
    pub const ACTION_EMPTY_BAG: u8 = 27;
    /// Measure the urine, amount in tens of ml.
    pub const ACTION_MEASURE_URINE: u8 = 28;
    pub const ACTION_ATTACH_NIGHT_BAG: u8 = 29;
    pub const ACTION_DETACH_NIGHT_BAG: u8 = 30;
    pub const ACTION_RINSE_AND_KEEP_BAG: u8 = 31;
    /// Flush the tube with water, amount in ml.
    pub const ACTION_FLUSH_TUBE: u8 = 32;
    pub const ACTION_CONNECT_FEED: u8 = 33;
    pub const ACTION_DISCONNECT_FEED: u8 = 34;
    pub const ACTION_CLEAN_TUBE_SITE: u8 = 35;
    pub const ACTION_CHECK_TUBE_SITE: u8 = 36;
    /// Change the balloon water, amount in ml.
    pub const ACTION_CHANGE_BALLOON_WATER: u8 = 37;
    pub const ACTION_CHOOSE_ACTIVITY: u8 = 38;
    pub const ACTION_DO_ACTIVITY: u8 = 39;
    pub const ACTION_GO_OUT_WITH_THEM: u8 = 40;
    pub const ACTION_AGREE_WHERE_TO_GO: u8 = 41;
    pub const ACTION_STAY_CLOSE: u8 = 42;
    pub const ACTION_DISTRACT: u8 = 43;
    pub const ACTION_REMOVE_TRIGGER: u8 = 44;
    pub const ACTION_KEEP_CALM_ATMOSPHERE: u8 = 45;
    /// Watch for the task's signs.
    pub const ACTION_WATCH_FOR_SIGNS: u8 = 46;
    pub const ACTION_TIME_IT: u8 = 47;
    pub const ACTION_RECOVERY_POSITION: u8 = 48;
    pub const ACTION_CALL_999: u8 = 49;
    /// Agree with them what to reorder, and order it.
    pub const ACTION_REORDER: u8 = 50;
    pub const ACTION_CHECK_STOCK: u8 = 51;
    /// Keep it charged.
    pub const ACTION_CHARGE: u8 = 52;
    pub const ACTION_CHAT: u8 = 53;
    /// Say it in the handover to the next carer.
    pub const ACTION_HANDOVER: u8 = 54;
    /// Look in on them without waking them.
    pub const ACTION_LOOK_IN: u8 = 55;
    pub const ACTION_OFFER_DRINK: u8 = 56;
    pub const ACTION_OFFER_FOOD: u8 = 57;
    /// Count what is left against the chart.
    pub const ACTION_COUNT_STOCK: u8 = 58;

    pub const THING_NONE: u8 = 0;
    pub const THING_RAZOR: u8 = 1;
    pub const THING_ELECTRIC_SHAVER: u8 = 2;
    pub const THING_SHAMPOO: u8 = 3;
    pub const THING_CALENDAR: u8 = 4;
    pub const THING_NAIL_CLIPPERS: u8 = 5;
    pub const THING_CLOTHES: u8 = 6;
    pub const THING_PAD: u8 = 7;
    pub const THING_WIPES: u8 = 8;
    pub const THING_BARRIER_CREAM: u8 = 9;
    pub const THING_PRESCRIBED_CREAM: u8 = 10;
    pub const THING_LEG_BAG: u8 = 11;
    pub const THING_NIGHT_BAG: u8 = 12;
    pub const THING_BOWL: u8 = 13;
    pub const THING_COOLED_BOILED_WATER: u8 = 14;
    pub const THING_SYRINGE: u8 = 15;
    pub const THING_FEED: u8 = 16;
    pub const THING_FEEDING_TUBE: u8 = 17;
    pub const THING_SOFT_CLOTH: u8 = 18;
    pub const THING_PATTERN_BLOCKS: u8 = 19;
    pub const THING_MOSAIC_PUZZLE: u8 = 20;
    pub const THING_CROSSWORD: u8 = 21;
    pub const THING_SPEECH_WORKBOOK: u8 = 22;
    pub const THING_JIGSAW: u8 = 23;
    pub const THING_KNIFE: u8 = 24;
    pub const THING_COOKER: u8 = 25;
    pub const THING_HOT_DRINK: u8 = 26;
    pub const THING_PHONE: u8 = 27;
    pub const THING_MEDICINE: u8 = 28;
    pub const THING_SUPPLIES: u8 = 29;
    pub const THING_GLOVES: u8 = 30;
    pub const THING_WASTE_BAG: u8 = 31;
    pub const THING_COMMODE: u8 = 32;
    pub const THING_WHEELCHAIR: u8 = 33;
    pub const THING_BOWEL_CHART: u8 = 34;
    pub const THING_MEDICINE_CHART: u8 = 35;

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
    pub const BODY_TUBE_SITE: u8 = 24;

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
    /// Any of the task's signs are seen.
    pub const WHEN_SIGNS_SEEN: u8 = 11;
    /// amount minutes have passed.
    pub const WHEN_AFTER_MINUTES: u8 = 12;
    pub const WHEN_COOKING: u8 = 13;
    pub const WHEN_USING_KNIFE: u8 = 14;
    pub const WHEN_HANDLING_HOT: u8 = 15;
    pub const WHEN_OUT: u8 = 16;
    pub const WHEN_AGITATED: u8 = 17;
    pub const WHEN_WET_OR_SOILED: u8 = 18;
    pub const WHEN_EVERY_VISIT: u8 = 19;
    pub const WHEN_BEFORE_MEDICINE: u8 = 20;
    pub const WHEN_AFTER_MEDICINE: u8 = 21;
    pub const WHEN_NIGHT: u8 = 22;
    pub const WHEN_MORNING: u8 = 23;
    pub const WHEN_ASLEEP: u8 = 24;
    /// None for amount days.
    pub const WHEN_NO_BOWEL_MOVEMENT_FOR_DAYS: u8 = 25;
}

impl Row for Task {
    type First64 = Task64;

    /// Zeroes the first 64 bytes, then copies into them the record's fields of the same names, verbatim.
    fn materialise(&mut self) {
        self._64 = Task64::new_zeroed();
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

const _: () = assert!(std::mem::size_of::<Task>() == 192);
const _: () = assert!(std::mem::offset_of!(Task, _64) == 0);

impl Stored for Task {
    const FILE: &'static str = "task";
    const FRESH: bool = false;
    type Needs<'a> = ();

    fn after_open(_rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        Ok(())
    }
}
