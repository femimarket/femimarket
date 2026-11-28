use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Like64 {
    /// The person it is for: the person's id.
    pub person: u64, // Offset 0..8   (8 bytes)
    /// The thing: one of the consts named by kind, such as ACTIVITY_ for KIND_ACTIVITY.
    pub code: u16, // Offset 8..10  (2 bytes)
    /// What sort of thing: one of the KIND_ consts.
    pub kind: u8, // Offset 10..11 (1 byte)
    /// How they feel about it: one of the FEELING_ consts.
    pub feeling: u8, // Offset 11..12 (1 byte)
    /// Unused.
    pub _pad: [u8; 4], // Offset 12..16 (4 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 16..24 (8 bytes)
    /// Unused.
    pub _pad_after_id: [u8; 40], // Offset 24..64 (40 bytes)
}

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Like {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Like64, // Offset 0..64   (64 bytes)
    /// The person it is for: the person's id.
    pub person: u64, // Offset 64..72  (8 bytes)
    /// The server clock when it was added or last changed, ms since 1970.
    pub time: i64, // Offset 72..80  (8 bytes)
    /// The thing: one of the consts named by kind, such as ACTIVITY_ for KIND_ACTIVITY.
    pub code: u16, // Offset 80..82  (2 bytes)
    /// What sort of thing: one of the KIND_ consts.
    pub kind: u8, // Offset 82..83  (1 byte)
    /// How they feel about it: one of the FEELING_ consts.
    pub feeling: u8, // Offset 83..84  (1 byte)
    /// Unused.
    pub _pad: [u8; 4], // Offset 84..88 (4 bytes)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 88..96 (8 bytes)
    /// Who added or last changed it.
    pub who: [u8; 32], // Offset 96..128 (32 bytes)
}

impl Like {
    pub const KIND_ACTIVITY: u8 = 1;
    pub const KIND_FOOD: u8 = 2;
    pub const KIND_DRINK: u8 = 3;
    pub const KIND_MUSIC: u8 = 4;
    pub const KIND_TV: u8 = 5;
    pub const KIND_PLACE: u8 = 6;
    pub const KIND_COLOUR: u8 = 7;
    pub const KIND_COMPANY: u8 = 8;
    pub const KIND_TRIGGER: u8 = 9;
    pub const KIND_COMFORT: u8 = 10;

    pub const FEELING_LOVES: u8 = 1;
    pub const FEELING_LIKES: u8 = 2;
    pub const FEELING_DISLIKES: u8 = 3;
    /// It upsets, irritates or worries them.
    pub const FEELING_UPSETS: u8 = 4;
    /// It helps when they are upset.
    pub const FEELING_CALMS: u8 = 5;

    pub const ACTIVITY_JIGSAW: u16 = 1;
    pub const ACTIVITY_PATTERN_BLOCKS: u16 = 2;
    pub const ACTIVITY_MOSAIC: u16 = 3;
    pub const ACTIVITY_CROSSWORD: u16 = 4;
    pub const ACTIVITY_WORD_SEARCH: u16 = 5;
    pub const ACTIVITY_SPEECH_WORKBOOK: u16 = 6;
    pub const ACTIVITY_READING: u16 = 7;
    pub const ACTIVITY_CARDS: u16 = 8;
    pub const ACTIVITY_BOARD_GAMES: u16 = 9;
    pub const ACTIVITY_BINGO: u16 = 10;
    pub const ACTIVITY_KNITTING: u16 = 11;
    pub const ACTIVITY_SEWING: u16 = 12;
    pub const ACTIVITY_PAINTING: u16 = 13;
    pub const ACTIVITY_GARDENING: u16 = 14;
    pub const ACTIVITY_COOKING: u16 = 15;
    pub const ACTIVITY_BAKING: u16 = 16;
    pub const ACTIVITY_WALKING: u16 = 17;
    pub const ACTIVITY_SHOPPING: u16 = 18;
    pub const ACTIVITY_SINGING: u16 = 19;
    pub const ACTIVITY_DANCING: u16 = 20;
    pub const ACTIVITY_PRAYER: u16 = 21;
    pub const ACTIVITY_CHATTING: u16 = 22;
    pub const ACTIVITY_PHOTOS: u16 = 23;
    pub const ACTIVITY_PETS: u16 = 24;
    pub const ACTIVITY_SPORT_WATCHING: u16 = 25;
    pub const ACTIVITY_EXERCISE: u16 = 26;
    pub const ACTIVITY_DIY: u16 = 27;
    pub const ACTIVITY_COMPUTER: u16 = 28;

    pub const FOOD_PORRIDGE: u16 = 1;
    pub const FOOD_CEREAL: u16 = 2;
    pub const FOOD_TOAST: u16 = 3;
    pub const FOOD_EGGS: u16 = 4;
    pub const FOOD_BISCUITS: u16 = 5;
    pub const FOOD_FRUIT: u16 = 6;
    pub const FOOD_YOGHURT: u16 = 7;
    pub const FOOD_SOUP: u16 = 8;
    pub const FOOD_SANDWICH: u16 = 9;
    pub const FOOD_CHIPS: u16 = 10;
    pub const FOOD_POTATOES: u16 = 11;
    pub const FOOD_RICE: u16 = 12;
    pub const FOOD_PASTA: u16 = 13;
    pub const FOOD_CHICKEN: u16 = 14;
    pub const FOOD_FISH: u16 = 15;
    pub const FOOD_BEEF: u16 = 16;
    pub const FOOD_LAMB: u16 = 17;
    pub const FOOD_PORK: u16 = 18;
    pub const FOOD_VEGETABLES: u16 = 19;
    pub const FOOD_CURRY: u16 = 20;
    pub const FOOD_DAL: u16 = 21;
    pub const FOOD_CHAPATI: u16 = 22;
    pub const FOOD_PUDDING: u16 = 23;
    pub const FOOD_CAKE: u16 = 24;
    pub const FOOD_CHOCOLATE: u16 = 25;
    pub const FOOD_CHEESE: u16 = 26;
    pub const FOOD_SPICY: u16 = 27;

    pub const DRINK_TEA: u16 = 1;
    pub const DRINK_COFFEE: u16 = 2;
    pub const DRINK_WATER: u16 = 3;
    pub const DRINK_SQUASH: u16 = 4;
    pub const DRINK_JUICE: u16 = 5;
    pub const DRINK_MILK: u16 = 6;
    pub const DRINK_HOT_CHOCOLATE: u16 = 7;
    pub const DRINK_FIZZY: u16 = 8;
    pub const DRINK_MALTED: u16 = 9;

    pub const MUSIC_CLASSICAL: u16 = 1;
    pub const MUSIC_HYMNS: u16 = 2;
    pub const MUSIC_JAZZ: u16 = 3;
    pub const MUSIC_BIG_BAND: u16 = 4;
    pub const MUSIC_ROCK_AND_ROLL: u16 = 5;
    pub const MUSIC_POP: u16 = 6;
    pub const MUSIC_COUNTRY: u16 = 7;
    pub const MUSIC_SOUL: u16 = 8;
    pub const MUSIC_REGGAE: u16 = 9;
    pub const MUSIC_BHANGRA: u16 = 10;
    pub const MUSIC_BOLLYWOOD: u16 = 11;
    pub const MUSIC_FOLK: u16 = 12;
    pub const MUSIC_MUSICALS: u16 = 13;
    pub const MUSIC_GOSPEL: u16 = 14;

    pub const TV_NEWS: u16 = 1;
    pub const TV_SOAPS: u16 = 2;
    pub const TV_QUIZ: u16 = 3;
    pub const TV_SPORT: u16 = 4;
    pub const TV_NATURE: u16 = 5;
    pub const TV_FILMS: u16 = 6;
    pub const TV_COMEDY: u16 = 7;
    pub const TV_DRAMA: u16 = 8;
    pub const TV_RELIGIOUS: u16 = 9;
    pub const TV_RADIO: u16 = 10;

    pub const PLACE_PARK: u16 = 1;
    pub const PLACE_SHOPS: u16 = 2;
    pub const PLACE_CAFE: u16 = 3;
    pub const PLACE_PUB: u16 = 4;
    pub const PLACE_CHURCH: u16 = 5;
    pub const PLACE_MOSQUE: u16 = 6;
    pub const PLACE_TEMPLE: u16 = 7;
    pub const PLACE_GURDWARA: u16 = 8;
    pub const PLACE_SYNAGOGUE: u16 = 9;
    pub const PLACE_DAY_CENTRE: u16 = 10;
    pub const PLACE_LIBRARY: u16 = 11;
    pub const PLACE_SEASIDE: u16 = 12;
    pub const PLACE_GARDEN: u16 = 13;
    pub const PLACE_FAMILY_HOME: u16 = 14;

    pub const COLOUR_RED: u16 = 1;
    pub const COLOUR_ORANGE: u16 = 2;
    pub const COLOUR_YELLOW: u16 = 3;
    pub const COLOUR_GREEN: u16 = 4;
    pub const COLOUR_BLUE: u16 = 5;
    pub const COLOUR_PURPLE: u16 = 6;
    pub const COLOUR_PINK: u16 = 7;
    pub const COLOUR_WHITE: u16 = 8;
    pub const COLOUR_BLACK: u16 = 9;
    pub const COLOUR_GREY: u16 = 10;
    pub const COLOUR_BROWN: u16 = 11;

    pub const COMPANY_FAMILY: u16 = 1;
    pub const COMPANY_FRIENDS: u16 = 2;
    pub const COMPANY_GROUPS: u16 = 3;
    pub const COMPANY_ONE_TO_ONE: u16 = 4;
    pub const COMPANY_OWN_COMPANY: u16 = 5;
    pub const COMPANY_SAME_CARERS: u16 = 6;

    pub const TRIGGER_NOISE: u16 = 1;
    pub const TRIGGER_MESS: u16 = 2;
    /// A dirty toilet or sink, or dirty plates left out.
    pub const TRIGGER_DIRTY_TOILET_OR_SINK: u16 = 3;
    pub const TRIGGER_BEING_RUSHED: u16 = 4;
    pub const TRIGGER_STRANGERS: u16 = 5;
    pub const TRIGGER_NEW_CARER: u16 = 6;
    pub const TRIGGER_LATE_CARER: u16 = 7;
    pub const TRIGGER_BEING_TOUCHED: u16 = 8;
    pub const TRIGGER_PAIN: u16 = 9;
    pub const TRIGGER_HUNGER: u16 = 10;
    pub const TRIGGER_TIREDNESS: u16 = 11;
    pub const TRIGGER_DARK: u16 = 12;
    pub const TRIGGER_CROWDS: u16 = 13;
    pub const TRIGGER_CHANGE_OF_ROUTINE: u16 = 14;
    pub const TRIGGER_BEING_TOLD_WHAT_TO_DO: u16 = 15;
    pub const TRIGGER_MONEY_WORRIES: u16 = 16;
    pub const TRIGGER_BEING_ALONE: u16 = 17;

    pub const COMFORT_REASSURANCE: u16 = 1;
    pub const COMFORT_QUIET: u16 = 2;
    pub const COMFORT_MUSIC: u16 = 3;
    pub const COMFORT_CUP_OF_TEA: u16 = 4;
    pub const COMFORT_CALL_FAMILY: u16 = 5;
    pub const COMFORT_WALK: u16 = 6;
    pub const COMFORT_DISTRACTION: u16 = 7;
    pub const COMFORT_REMOVE_TRIGGER: u16 = 8;
    pub const COMFORT_TIME_ALONE: u16 = 9;
    pub const COMFORT_HOLD_HAND: u16 = 10;
    pub const COMFORT_PRAYER: u16 = 11;
    pub const COMFORT_TV: u16 = 12;
    pub const COMFORT_PHOTOS: u16 = 13;
}

impl Row for Like {
    type First64 = Like64;

    /// Zeroes the first 64 bytes, then copies into them the record's fields of the same names, verbatim.
    fn materialise(&mut self) {
        self._64 = Like64::new_zeroed();
        self._64.id = self.id;
        self._64.person = self.person;
        self._64.code = self.code;
        self._64.kind = self.kind;
        self._64.feeling = self.feeling;
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::size_of::<Like>() == 128);
const _: () = assert!(std::mem::offset_of!(Like, _64) == 0);

impl Stored for Like {
    const FILE: &'static str = "like";
    const FRESH: bool = false;
    type Needs<'a> = ();

    fn after_open(_rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        Ok(())
    }
}
