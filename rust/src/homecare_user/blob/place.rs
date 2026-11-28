use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Place64 {
    /// The person it is for: the person's id.
    pub person: u64, // Offset 0..8   (8 bytes)
    /// The thing: one of the THING_ consts.
    pub thing: u16, // Offset 8..10  (2 bytes)
    /// The room: one of the ROOM_ consts.
    pub room: u8, // Offset 10..11 (1 byte)
    /// The floor, 0 ground, 1 first, -1 basement.
    pub floor: i8, // Offset 11..12 (1 byte)
    /// Unused.
    pub _pad: [u8; 4], // Offset 12..16 (4 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 16..24 (8 bytes)
    /// Unused.
    pub _pad_after_id: [u8; 40], // Offset 24..64 (40 bytes)
}

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Place {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Place64, // Offset 0..64    (64 bytes)
    /// The person it is for: the person's id.
    pub person: u64, // Offset 64..72   (8 bytes)
    /// The server clock when it was added or last changed, ms since 1970.
    pub time: i64, // Offset 72..80   (8 bytes)
    /// The exact product when it matters, a SNOMED CT product id, such as a prescribed cream; 0 = any.
    pub product: u64, // Offset 80..88   (8 bytes)
    /// The thing: one of the THING_ consts.
    pub thing: u16, // Offset 88..90   (2 bytes)
    /// The room: one of the ROOM_ consts.
    pub room: u8, // Offset 90..91   (1 byte)
    /// The floor, 0 ground, 1 first, -1 basement.
    pub floor: i8, // Offset 91..92   (1 byte)
    /// Where in the room: one of the SPOT_ consts.
    pub spot: u8, // Offset 92..93   (1 byte)
    /// The shelf or drawer, counted from the top, 1 first; 0 = none.
    pub shelf: u8, // Offset 93..94   (1 byte)
    /// What it is in: one of the CONTAINER_ consts.
    pub container: u8, // Offset 94..95   (1 byte)
    /// The container's colour: one of the COLOUR_ consts.
    pub colour: u8, // Offset 95..96   (1 byte)
    /// Something easy to see that it is by: one of the LANDMARK_ consts.
    pub landmark: u8, // Offset 96..97   (1 byte)
    /// Which way from the landmark: one of the SIDE_ consts.
    pub side: u8, // Offset 97..98   (1 byte)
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

impl Place {
    /// The signed form saying not to restart their heart, for a paramedic.
    pub const THING_RESUSCITATE_FORM: u16 = 1;
    pub const THING_CARE_PLAN: u16 = 2;
    pub const THING_RECORDS: u16 = 3;
    pub const THING_KEY_SAFE: u16 = 4;
    pub const THING_SPARE_KEY: u16 = 5;
    pub const THING_MEDICINE: u16 = 6;
    pub const THING_MEDICINE_CHART: u16 = 7;
    pub const THING_EMERGENCY_MEDICINE: u16 = 8;
    pub const THING_CREAMS: u16 = 9;
    pub const THING_THICKENER: u16 = 10;
    pub const THING_WASH_PRODUCTS: u16 = 11;
    pub const THING_TOWELS: u16 = 12;
    pub const THING_FLANNELS: u16 = 13;
    pub const THING_WASH_BOWL: u16 = 14;
    pub const THING_TOOTHBRUSH: u16 = 15;
    pub const THING_DENTURE_POT: u16 = 16;
    pub const THING_CLOTHES: u16 = 17;
    pub const THING_NIGHTWEAR: u16 = 18;
    pub const THING_BED_LINEN: u16 = 19;
    pub const THING_PADS: u16 = 20;
    pub const THING_BED_MATS: u16 = 21;
    pub const THING_WIPES: u16 = 22;
    pub const THING_GLOVES_AND_APRONS: u16 = 23;
    pub const THING_CATHETER_BAGS: u16 = 24;
    pub const THING_FEED_AND_TUBES: u16 = 25;
    pub const THING_SYRINGES: u16 = 26;
    pub const THING_GLUCOSE_READER: u16 = 27;
    pub const THING_SUGARY_DRINK: u16 = 28;
    pub const THING_SLING: u16 = 29;
    pub const THING_SLIDE_SHEET: u16 = 30;
    pub const THING_WALKING_AID: u16 = 31;
    pub const THING_WHEELCHAIR: u16 = 32;
    pub const THING_COMMODE: u16 = 33;
    pub const THING_ACTIVITIES: u16 = 34;
    pub const THING_CALENDAR: u16 = 35;
    pub const THING_CLINICAL_WASTE_BIN: u16 = 36;
    pub const THING_HOUSEHOLD_BIN: u16 = 37;
    pub const THING_RECYCLING_BIN: u16 = 38;
    pub const THING_CLEANING_PRODUCTS: u16 = 39;
    pub const THING_VACUUM: u16 = 40;
    pub const THING_WASHING_MACHINE: u16 = 41;
    pub const THING_STOP_TAP: u16 = 42;
    pub const THING_FUSE_BOX: u16 = 43;
    pub const THING_GAS_METER: u16 = 44;
    pub const THING_TORCH: u16 = 45;
    pub const THING_FIRST_AID_KIT: u16 = 46;
    pub const THING_OXYGEN: u16 = 47;
    pub const THING_PHONE_CHARGER: u16 = 48;

    pub const ROOM_KITCHEN: u8 = 1;
    pub const ROOM_LIVING_ROOM: u8 = 2;
    pub const ROOM_DINING_ROOM: u8 = 3;
    pub const ROOM_THEIR_BEDROOM: u8 = 4;
    pub const ROOM_SPARE_ROOM: u8 = 5;
    pub const ROOM_BATHROOM: u8 = 6;
    pub const ROOM_SHOWER_ROOM: u8 = 7;
    pub const ROOM_TOILET: u8 = 8;
    pub const ROOM_HALLWAY: u8 = 9;
    pub const ROOM_LANDING: u8 = 10;
    pub const ROOM_BACK_ROOM: u8 = 11;
    pub const ROOM_CONSERVATORY: u8 = 12;
    pub const ROOM_UTILITY: u8 = 13;
    pub const ROOM_PORCH: u8 = 14;
    pub const ROOM_GARAGE: u8 = 15;
    pub const ROOM_FRONT_OUTSIDE: u8 = 16;
    pub const ROOM_BACK_OUTSIDE: u8 = 17;
    pub const ROOM_SIDE_OUTSIDE: u8 = 18;

    pub const SPOT_TABLE: u8 = 1;
    pub const SPOT_BEDSIDE_TABLE: u8 = 2;
    pub const SPOT_CUPBOARD: u8 = 3;
    pub const SPOT_SHELF: u8 = 4;
    pub const SPOT_DRAWER: u8 = 5;
    pub const SPOT_LARDER: u8 = 6;
    pub const SPOT_FRIDGE: u8 = 7;
    pub const SPOT_FRIDGE_DOOR: u8 = 8;
    pub const SPOT_WARDROBE: u8 = 9;
    pub const SPOT_CHEST_OF_DRAWERS: u8 = 10;
    pub const SPOT_COUNTER: u8 = 11;
    pub const SPOT_UNDER_SINK: u8 = 12;
    pub const SPOT_UNDER_BED: u8 = 13;
    pub const SPOT_FLOOR: u8 = 14;
    pub const SPOT_STOOL: u8 = 15;
    pub const SPOT_WINDOWSILL: u8 = 16;
    pub const SPOT_WALL: u8 = 17;
    pub const SPOT_BEHIND_DOOR: u8 = 18;
    pub const SPOT_CABINET: u8 = 19;
    pub const SPOT_BIN_STORE: u8 = 20;

    pub const CONTAINER_NONE: u8 = 0;
    pub const CONTAINER_FOLDER: u8 = 1;
    pub const CONTAINER_BOX: u8 = 2;
    pub const CONTAINER_FIRST_AID_BOX: u8 = 3;
    pub const CONTAINER_BAG: u8 = 4;
    pub const CONTAINER_BASKET: u8 = 5;
    pub const CONTAINER_PACKETS: u8 = 6;
    pub const CONTAINER_DOSETTE_BOX: u8 = 7;
    pub const CONTAINER_TRAY: u8 = 8;
    pub const CONTAINER_BOWL: u8 = 9;
    pub const CONTAINER_TIN: u8 = 10;
    pub const CONTAINER_LOCKED_BOX: u8 = 11;

    pub const COLOUR_NONE: u8 = 0;
    pub const COLOUR_RED: u8 = 1;
    pub const COLOUR_ORANGE: u8 = 2;
    pub const COLOUR_YELLOW: u8 = 3;
    pub const COLOUR_GREEN: u8 = 4;
    pub const COLOUR_BLUE: u8 = 5;
    pub const COLOUR_PURPLE: u8 = 6;
    pub const COLOUR_PINK: u8 = 7;
    pub const COLOUR_WHITE: u8 = 8;
    pub const COLOUR_BLACK: u8 = 9;
    pub const COLOUR_GREY: u8 = 10;
    pub const COLOUR_BROWN: u8 = 11;
    pub const COLOUR_CLEAR: u8 = 12;

    pub const LANDMARK_NONE: u8 = 0;
    pub const LANDMARK_KETTLE: u8 = 1;
    pub const LANDMARK_SINK: u8 = 2;
    pub const LANDMARK_COOKER: u8 = 3;
    pub const LANDMARK_FRIDGE: u8 = 4;
    pub const LANDMARK_MICROWAVE: u8 = 5;
    pub const LANDMARK_BED: u8 = 6;
    pub const LANDMARK_TV: u8 = 7;
    pub const LANDMARK_FRONT_DOOR: u8 = 8;
    pub const LANDMARK_BACK_DOOR: u8 = 9;
    pub const LANDMARK_STAIRS: u8 = 10;
    pub const LANDMARK_WINDOW: u8 = 11;
    pub const LANDMARK_TOILET: u8 = 12;
    pub const LANDMARK_BATH: u8 = 13;
    pub const LANDMARK_SHOWER: u8 = 14;
    pub const LANDMARK_RADIATOR: u8 = 15;
    pub const LANDMARK_CONSERVATORY_DOOR: u8 = 16;
    pub const LANDMARK_THEIR_CHAIR: u8 = 17;

    pub const SIDE_AT: u8 = 0;
    pub const SIDE_LEFT_OF: u8 = 1;
    pub const SIDE_RIGHT_OF: u8 = 2;
    pub const SIDE_ABOVE: u8 = 3;
    pub const SIDE_BELOW: u8 = 4;
    pub const SIDE_BEHIND: u8 = 5;
    pub const SIDE_OPPOSITE: u8 = 6;
}

impl Row for Place {
    type First64 = Place64;

    /// Zeroes the first 64 bytes, then copies the person, the thing, the room and the floor into them.
    fn materialise(&mut self) {
        self._64 = Place64::new_zeroed();
        self._64.id = self.id;
        self._64.person = self.person;
        self._64.thing = self.thing;
        self._64.room = self.room;
        self._64.floor = self.floor;
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::size_of::<Place>() == 192);
const _: () = assert!(std::mem::offset_of!(Place, _64) == 0);

impl Stored for Place {
    const FILE: &'static str = "place";
    const FRESH: bool = false;
    type Needs<'a> = ();

    fn after_open(_rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        Ok(())
    }
}
