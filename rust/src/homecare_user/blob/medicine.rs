use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Medicine64 {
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
pub struct Medicine {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Medicine64, // Offset 0..64    (64 bytes)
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
    /// How much, as the action names: ml; 0 otherwise.
    pub amount: u8, // Offset 137..138 (1 byte)
    /// Unused.
    pub _pad: [u8; 2], // Offset 138..140 (2 bytes)
    /// How it is taken: one of the ROUTE_ consts.
    pub route: u8, // Offset 140..141 (1 byte)
    /// What the carer does: one of the GIVE_ consts.
    pub give: u8, // Offset 141..142 (1 byte)
    /// How it is packed: one of the PACKED_ consts.
    pub packed: u8, // Offset 142..143 (1 byte)
    /// Who orders and collects it: one of the SUPPLIER_ consts.
    pub supplier: u8, // Offset 143..144 (1 byte)
    /// The unit of dose: one of the UNIT_ consts.
    pub unit: u8, // Offset 144..145 (1 byte)
    /// When to take it around food: one of the FOOD_ consts.
    pub with_food: u8, // Offset 145..146 (1 byte)
    /// The most doses in 24 hours, for one taken when needed; 0 = no limit set.
    pub max_doses: u8, // Offset 146..147 (1 byte)
    /// The fewest hours between doses, for one taken when needed; 0 = no limit set.
    pub min_hours: u8, // Offset 147..148 (1 byte)
    /// How much at this time, in thousandths of unit, such as 1000 for one tablet.
    pub dose: u32, // Offset 148..152 (4 bytes)
    /// The medicine, a SNOMED CT product id, which gives its name, strength and form.
    pub product: u64, // Offset 152..160 (8 bytes)
    /// What it is for, a SNOMED CT concept id; 0 = not known.
    pub condition: u64, // Offset 160..168 (8 bytes)
    /// What to watch for or avoid, one bit each: the WARNING_ consts.
    pub warnings: u32, // Offset 168..172 (4 bytes)
    /// Unused.
    pub _pad2: [u8; 4], // Offset 172..176 (4 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 176..184 (8 bytes)
    /// Unused.
    pub _pad2_after_id: [u8; 8], // Offset 184..192 (8 bytes)
}

impl Medicine {
    pub const ROUTE_MOUTH: u8 = 1;
    /// Through a tube into the stomach.
    pub const ROUTE_TUBE: u8 = 2;
    pub const ROUTE_UNDER_TONGUE: u8 = 3;
    pub const ROUTE_SKIN: u8 = 4;
    pub const ROUTE_EYE: u8 = 5;
    pub const ROUTE_EAR: u8 = 6;
    pub const ROUTE_NOSE: u8 = 7;
    pub const ROUTE_INHALED: u8 = 8;
    pub const ROUTE_INJECTION: u8 = 9;
    pub const ROUTE_PATCH: u8 = 10;
    pub const ROUTE_RECTAL: u8 = 11;
    pub const ROUTE_VAGINAL: u8 = 12;

    pub const GIVE_NOT_SET: u8 = 0;
    /// They take it themselves; the carer reminds them.
    pub const GIVE_REMIND: u8 = 1;
    /// They take it with help, such as opening the pack.
    pub const GIVE_ASSIST: u8 = 2;
    /// The carer gives it to them.
    pub const GIVE_ADMINISTER: u8 = 3;

    pub const PACKED_ORIGINAL_BOX: u8 = 1;
    pub const PACKED_PHARMACY_BLISTER: u8 = 2;
    pub const PACKED_FAMILY_DOSETTE: u8 = 3;
    pub const PACKED_PHARMACY_DOSETTE: u8 = 4;
    pub const PACKED_BOTTLE: u8 = 5;
    pub const PACKED_TUBE: u8 = 6;
    pub const PACKED_INHALER: u8 = 7;
    pub const PACKED_PEN: u8 = 8;

    pub const SUPPLIER_THEM: u8 = 1;
    pub const SUPPLIER_FAMILY: u8 = 2;
    pub const SUPPLIER_PHARMACY_DELIVERS: u8 = 3;
    pub const SUPPLIER_PROVIDER: u8 = 4;
    pub const SUPPLIER_NURSE: u8 = 5;

    pub const UNIT_TABLET: u8 = 1;
    pub const UNIT_CAPSULE: u8 = 2;
    pub const UNIT_MG: u8 = 3;
    pub const UNIT_MICROGRAM: u8 = 4;
    pub const UNIT_ML: u8 = 5;
    pub const UNIT_DROP: u8 = 6;
    pub const UNIT_PUFF: u8 = 7;
    pub const UNIT_PATCH: u8 = 8;
    pub const UNIT_SACHET: u8 = 9;
    /// Units of insulin.
    pub const UNIT_INSULIN_UNIT: u8 = 10;
    pub const UNIT_APPLICATION: u8 = 11;

    pub const FOOD_ANY_TIME: u8 = 0;
    pub const FOOD_WITH_FOOD: u8 = 1;
    pub const FOOD_BEFORE_FOOD: u8 = 2;
    pub const FOOD_AFTER_FOOD: u8 = 3;
    pub const FOOD_EMPTY_STOMACH: u8 = 4;

    pub const WARNING_DROWSY: u32 = 1;
    pub const WARNING_NO_ALCOHOL: u32 = 1 << 1;
    pub const WARNING_NO_DRIVING: u32 = 1 << 2;
    pub const WARNING_NO_GRAPEFRUIT: u32 = 1 << 3;
    /// Contains paracetamol: give nothing else that does.
    pub const WARNING_CONTAINS_PARACETAMOL: u32 = 1 << 4;
    pub const WARNING_AVOID_SUN: u32 = 1 << 5;
    pub const WARNING_SWALLOW_WHOLE: u32 = 1 << 6;
    pub const WARNING_DISSOLVE_FIRST: u32 = 1 << 7;
    pub const WARNING_FULL_GLASS_OF_WATER: u32 = 1 << 8;
    pub const WARNING_STAY_UPRIGHT_30_MINUTES: u32 = 1 << 9;
    pub const WARNING_NO_INDIGESTION_REMEDIES_NEAR: u32 = 1 << 10;
    pub const WARNING_NO_MILK_NEAR: u32 = 1 << 11;
    /// A controlled drug: count and sign for it.
    pub const WARNING_CONTROLLED_DRUG: u32 = 1 << 12;
    /// Give within 30 minutes of the time.
    pub const WARNING_TIME_CRITICAL: u32 = 1 << 13;
    pub const WARNING_BLOOD_THINNER: u32 = 1 << 14;
    pub const WARNING_CHECK_PULSE_FIRST: u32 = 1 << 15;
    pub const WARNING_CHECK_BLOOD_SUGAR_FIRST: u32 = 1 << 16;
    pub const WARNING_NEVER_CRUSH: u32 = 1 << 17;
    pub const WARNING_COMPLETE_THE_COURSE: u32 = 1 << 18;
    pub const WARNING_CHANGES_URINE_COLOUR: u32 = 1 << 19;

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
    pub const ACTION_POP_FROM_PACK: u8 = 16;
    pub const ACTION_GIVE_WITH_WATER: u8 = 17;
    pub const ACTION_DISSOLVE: u8 = 18;
    /// Flush the tube with water, amount in ml.
    pub const ACTION_FLUSH_TUBE: u8 = 19;
    pub const ACTION_GIVE_VIA_TUBE: u8 = 20;
    pub const ACTION_APPLY: u8 = 21;
    pub const ACTION_PUT_IN_DROPS: u8 = 22;
    pub const ACTION_SHAKE_INHALER: u8 = 23;
    pub const ACTION_CHECK_SWALLOWED: u8 = 24;
    /// Sign the medicine chart.
    pub const ACTION_SIGN_CHART: u8 = 25;
    pub const ACTION_CHECK_STOCK: u8 = 26;
    pub const ACTION_REORDER: u8 = 27;
    pub const ACTION_RETURN_TO_PHARMACY: u8 = 28;
    pub const ACTION_ROTATE_SITE: u8 = 29;

    pub const THING_NONE: u8 = 0;
    pub const THING_WATER: u8 = 1;
    pub const THING_COOLED_BOILED_WATER: u8 = 2;
    pub const THING_JUG: u8 = 3;
    pub const THING_SYRINGE: u8 = 4;
    pub const THING_CUP: u8 = 5;
    pub const THING_SPACER: u8 = 6;
    pub const THING_GLOVES: u8 = 7;
    pub const THING_MEDICINE_CHART: u8 = 8;
    pub const THING_DOSETTE_BOX: u8 = 9;
    pub const THING_BREAKFAST: u8 = 10;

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
    pub const BODY_EYES: u8 = 24;
    pub const BODY_EARS: u8 = 25;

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
    pub const WHEN_WITH_BREAKFAST: u8 = 11;
    pub const WHEN_BEFORE_DOSE: u8 = 12;
    pub const WHEN_AFTER_DOSE: u8 = 13;
    pub const WHEN_STOCK_LOW: u8 = 14;
}

impl Row for Medicine {
    type First64 = Medicine64;

    /// Zeroes the first 64 bytes, then copies into them the record's fields of the same names, verbatim.
    fn materialise(&mut self) {
        self._64 = Medicine64::new_zeroed();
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

const _: () = assert!(std::mem::size_of::<Medicine>() == 192);
const _: () = assert!(std::mem::offset_of!(Medicine, _64) == 0);

impl Stored for Medicine {
    const FILE: &'static str = "medicine";
    const FRESH: bool = false;
    type Needs<'a> = ();

    fn after_open(_rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        Ok(())
    }
}
