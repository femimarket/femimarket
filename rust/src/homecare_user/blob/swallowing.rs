use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Swallowing64 {
    /// The person it is for: the person's id.
    pub person: u64, // Offset 0..8   (8 bytes)
    /// The day the therapist signed it, days since 1970.
    pub signed_off: i32, // Offset 8..12  (4 bytes)
    /// How long they stay sitting upright after eating, in minutes: the visit must last this long after the meal.
    pub upright_minutes: u16, // Offset 12..14 (2 bytes)
    /// The IDDSI food level, 3 (liquidised) to 7 (regular).
    pub food_level: u8, // Offset 14..15 (1 byte)
    /// The IDDSI drink level, 0 (thin) to 4 (extremely thick).
    pub drink_level: u8, // Offset 15..16 (1 byte)
    /// 1: they are also fed through a tube into the stomach.
    pub tube: u8, // Offset 16..17 (1 byte)
    /// Unused.
    pub _pad: [u8; 7], // Offset 17..24 (7 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 24..32 (8 bytes)
    /// Unused.
    pub _pad_after_id: [u8; 32], // Offset 32..64 (32 bytes)
}

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Swallowing {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Swallowing64, // Offset 0..64    (64 bytes)
    /// The person it is for: the person's id.
    pub person: u64, // Offset 64..72   (8 bytes)
    /// The server clock when it was added or last changed, ms since 1970.
    pub time: i64, // Offset 72..80   (8 bytes)
    /// The thickener, a SNOMED CT product id: brands thicken differently, so only this one; 0 = none.
    pub thickener: u64, // Offset 80..88   (8 bytes)
    /// The day the therapist signed it, days since 1970.
    pub signed_off: i32, // Offset 88..92   (4 bytes)
    /// How long they stay sitting upright after eating, in minutes: the visit must last this long after the meal.
    pub upright_minutes: u16, // Offset 92..94   (2 bytes)
    /// The drink, in ml, that thickener_scoops thicken.
    pub thickener_ml: u16, // Offset 94..96   (2 bytes)
    /// The textures never to give, one bit each: the TEXTURE_ consts.
    pub textures: u16, // Offset 96..98   (2 bytes)
    /// The signs food or drink went the wrong way, one bit each: the SIGN_ consts. Seen: stop the meal.
    pub signs: u16, // Offset 98..100  (2 bytes)
    /// The aids to use, one bit each: the AID_ consts.
    pub use_aids: u16, // Offset 100..102 (2 bytes)
    /// The aids never to use, one bit each: the AID_ consts.
    pub never_aids: u16, // Offset 102..104 (2 bytes)
    /// The IDDSI food level, 3 (liquidised) to 7 (regular).
    pub food_level: u8, // Offset 104..105 (1 byte)
    /// The IDDSI drink level, 0 (thin) to 4 (extremely thick).
    pub drink_level: u8, // Offset 105..106 (1 byte)
    /// 1: they are also fed through a tube into the stomach.
    pub tube: u8, // Offset 106..107 (1 byte)
    /// Level scoops of thickener per thickener_ml of drink.
    pub thickener_scoops: u8, // Offset 107..108 (1 byte)
    /// How upright they sit to eat, in degrees, 90 = straight up.
    pub sit_degrees: u8, // Offset 108..109 (1 byte)
    /// 1: chin tucked down while swallowing.
    pub chin_tuck: u8, // Offset 109..110 (1 byte)
    /// 1: they cough no warning when food goes the wrong way: watch the signs.
    pub silent_risk: u8, // Offset 110..111 (1 byte)
    /// Unused.
    pub _pad: [u8; 1], // Offset 111..112 (1 byte)
    /// The therapist's HCPC registration, such as SL12345: only they may change the levels.
    pub assessor: [u8; 8], // Offset 112..120 (8 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 120..128 (8 bytes)
    /// Who added or last changed it.
    pub who: [u8; 32], // Offset 128..160 (32 bytes)
    /// Foods never to give, one bit each: the FOOD_ consts.
    pub avoid: u64, // Offset 160..168 (8 bytes)
    /// Unused.
    pub _pad3: [u8; 24], // Offset 168..192 (24 bytes)
}

impl Swallowing {
    /// Food with both liquid and bits, such as soup with pieces or cereal in milk.
    pub const TEXTURE_MIXED: u16 = 1;
    pub const TEXTURE_HARD: u16 = 2;
    pub const TEXTURE_CRUNCHY: u16 = 4;
    pub const TEXTURE_CHEWY: u16 = 8;
    pub const TEXTURE_STRINGY: u16 = 16;
    pub const TEXTURE_DRY_CRUMBLY: u16 = 32;
    pub const TEXTURE_STICKY: u16 = 64;
    /// Round, such as grapes or peas.
    pub const TEXTURE_ROUND: u16 = 128;
    /// Skins, husks or pips.
    pub const TEXTURE_SKINS: u16 = 256;
    /// Floppy, such as lettuce.
    pub const TEXTURE_FLOPPY: u16 = 512;
    /// Juicy, where the juice runs apart from the food, such as melon.
    pub const TEXTURE_JUICY: u16 = 1024;
    /// Melts to thin liquid, such as ice cream or jelly.
    pub const TEXTURE_MELTS: u16 = 2048;

    pub const SIGN_COUGH: u16 = 1;
    pub const SIGN_CHOKING: u16 = 2;
    pub const SIGN_WATERY_EYES: u16 = 4;
    pub const SIGN_FLUSHED_FACE: u16 = 8;
    pub const SIGN_WET_GURGLY_VOICE: u16 = 16;
    pub const SIGN_RATTLY_BREATH: u16 = 32;
    pub const SIGN_BREATHLESS: u16 = 64;
    pub const SIGN_FOOD_LEFT_IN_MOUTH: u16 = 128;
    pub const SIGN_DRIBBLING: u16 = 256;
    pub const SIGN_TEMPERATURE: u16 = 512;

    /// A cup with a cut-out for the nose, so the chin stays down.
    pub const AID_NOSE_CUT_CUP: u16 = 1;
    pub const AID_SPOUTED_BEAKER: u16 = 2;
    pub const AID_STRAW: u16 = 4;
    pub const AID_TEASPOON: u16 = 8;
    pub const AID_PLATE_GUARD: u16 = 16;
    pub const AID_ADAPTED_CUTLERY: u16 = 32;
    pub const AID_TWO_HANDLED_CUP: u16 = 64;
    pub const AID_NON_SLIP_MAT: u16 = 128;

    pub const FOOD_BREAD: u64 = 1;
    pub const FOOD_TOAST: u64 = 1 << 1;
    pub const FOOD_SAUSAGE: u64 = 1 << 2;
    pub const FOOD_PEAS: u64 = 1 << 3;
    pub const FOOD_SWEETCORN: u64 = 1 << 4;
    pub const FOOD_NUTS: u64 = 1 << 5;
    pub const FOOD_GRAPES: u64 = 1 << 6;
    pub const FOOD_CAKE: u64 = 1 << 7;
    pub const FOOD_DOUGHNUT: u64 = 1 << 8;
    pub const FOOD_BISCUITS: u64 = 1 << 9;
    pub const FOOD_CRISPS: u64 = 1 << 10;
    pub const FOOD_STEAK: u64 = 1 << 11;
    pub const FOOD_CHOPS: u64 = 1 << 12;
    pub const FOOD_CHICKEN_ON_BONE: u64 = 1 << 13;
    pub const FOOD_FISH_WITH_BONES: u64 = 1 << 14;
    pub const FOOD_RAW_VEGETABLES: u64 = 1 << 15;
    pub const FOOD_SALAD: u64 = 1 << 16;
    pub const FOOD_RICE: u64 = 1 << 17;
    pub const FOOD_MINCE_WITH_GRAVY: u64 = 1 << 18;
    pub const FOOD_SOUP_WITH_BITS: u64 = 1 << 19;
    pub const FOOD_CEREAL_IN_MILK: u64 = 1 << 20;
    pub const FOOD_BOILED_SWEETS: u64 = 1 << 21;
    pub const FOOD_CHEWING_GUM: u64 = 1 << 22;
    pub const FOOD_POPCORN: u64 = 1 << 23;
    pub const FOOD_DRIED_FRUIT: u64 = 1 << 24;
    pub const FOOD_PASTRY: u64 = 1 << 25;
    pub const FOOD_CHAPATI: u64 = 1 << 26;
    pub const FOOD_ICE_CREAM: u64 = 1 << 27;
    pub const FOOD_JELLY: u64 = 1 << 28;
    pub const FOOD_MARSHMALLOW: u64 = 1 << 29;
    pub const FOOD_CHEESE_LUMPS: u64 = 1 << 30;
    pub const FOOD_PORRIDGE_LUMPY: u64 = 1 << 31;
}

impl Row for Swallowing {
    type First64 = Swallowing64;

    /// Zeroes the first 64 bytes, then copies into them the record's fields of the same names, verbatim.
    fn materialise(&mut self) {
        self._64 = Swallowing64::new_zeroed();
        self._64.id = self.id;
        self._64.person = self.person;
        self._64.signed_off = self.signed_off;
        self._64.upright_minutes = self.upright_minutes;
        self._64.food_level = self.food_level;
        self._64.drink_level = self.drink_level;
        self._64.tube = self.tube;
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::size_of::<Swallowing>() == 192);
const _: () = assert!(std::mem::offset_of!(Swallowing, _64) == 0);

impl Stored for Swallowing {
    const FILE: &'static str = "swallowing";
    const FRESH: bool = false;
    type Needs<'a> = ();

    fn after_open(_rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        Ok(())
    }
}
