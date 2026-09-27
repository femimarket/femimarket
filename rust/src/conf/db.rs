pub mod care {
    use crate::conf::db::music::ListAsset;

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ListDoc {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,                // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],         // Offset 10..16 (6 bytes - Header Total: 16B)
        pub user_id: u64,             // Offset 16..24 (8 bytes)
        pub b_id: u64,            // Offset 57..64 (7 bytes)
        pub doc_type: u8,           // Offset 24..25 (1 byte)
    }

    impl ListDoc {
        pub const DOC_TYPE_SLOT: u8 = 0;
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ListRota {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,                // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],         // Offset 10..16 (6 bytes - Header Total: 16B)
        pub user_id: u64,             // Offset 16..24 (8 bytes)
        pub second3: u8,              // Offset 24..25 (1 byte)
        pub note: [u8; 32],           // Offset 25..57 (32 bytes)
        _pad: [u8; 7],                // Offset 57..64 (7 bytes)
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ListWhitelist {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,                // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],         // Offset 10..16 (6 bytes - Header Total: 16B)
        pub staff_id: u64,            // Offset 16..24 (8 bytes)
        pub b_id: u64,                // Offset 24..32 (8 bytes)
        pub b_kind: u8,               // Offset 32..33 (1 byte)
        _pad: [u8; 31],               // Offset 33..64 (31 bytes)
    }

    impl ListWhitelist {
        pub const B_KIND_SHIFT: u8 = 0;
        pub const B_KIND_STAFF: u8 = 1;
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ListHoliday {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,                // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],         // Offset 10..16 (6 bytes - Header Total: 16B)
        pub staff_id: u64,            // Offset 16..24 (8 bytes)
        pub availability: u8,         // Offset 24..25 (1 byte)
        pub is_on: u8,                // Offset 25..26 (1 byte)
        pub reason: [u8; 32],         // Offset 26..58 (32 bytes)
        _pad: [u8; 6],                // Offset 58..64 (6 bytes)
    }

    impl ListHoliday {
        pub const AVAILABILITY_MONDAY_MORNING: u8 = 0;
        pub const AVAILABILITY_MONDAY_LUNCH: u8 = 1;
        pub const AVAILABILITY_MONDAY_TEA: u8 = 2;
        pub const AVAILABILITY_MONDAY_EVENING: u8 = 3;
        pub const AVAILABILITY_MONDAY_NIGHT: u8 = 4;
        pub const AVAILABILITY_TUESDAY_MORNING: u8 = 5;
        pub const AVAILABILITY_TUESDAY_LUNCH: u8 = 6;
        pub const AVAILABILITY_TUESDAY_TEA: u8 = 7;
        pub const AVAILABILITY_TUESDAY_EVENING: u8 = 8;
        pub const AVAILABILITY_TUESDAY_NIGHT: u8 = 9;
        pub const AVAILABILITY_WEDNESDAY_MORNING: u8 = 10;
        pub const AVAILABILITY_WEDNESDAY_LUNCH: u8 = 11;
        pub const AVAILABILITY_WEDNESDAY_TEA: u8 = 12;
        pub const AVAILABILITY_WEDNESDAY_EVENING: u8 = 13;
        pub const AVAILABILITY_WEDNESDAY_NIGHT: u8 = 14;
        pub const AVAILABILITY_THURSDAY_MORNING: u8 = 15;
        pub const AVAILABILITY_THURSDAY_LUNCH: u8 = 16;
        pub const AVAILABILITY_THURSDAY_TEA: u8 = 17;
        pub const AVAILABILITY_THURSDAY_EVENING: u8 = 18;
        pub const AVAILABILITY_THURSDAY_NIGHT: u8 = 19;
        pub const AVAILABILITY_FRIDAY_MORNING: u8 = 20;
        pub const AVAILABILITY_FRIDAY_LUNCH: u8 = 21;
        pub const AVAILABILITY_FRIDAY_TEA: u8 = 22;
        pub const AVAILABILITY_FRIDAY_EVENING: u8 = 23;
        pub const AVAILABILITY_FRIDAY_NIGHT: u8 = 24;
        pub const AVAILABILITY_SATURDAY_MORNING: u8 = 25;
        pub const AVAILABILITY_SATURDAY_LUNCH: u8 = 26;
        pub const AVAILABILITY_SATURDAY_TEA: u8 = 27;
        pub const AVAILABILITY_SATURDAY_EVENING: u8 = 28;
        pub const AVAILABILITY_SATURDAY_NIGHT: u8 = 29;
        pub const AVAILABILITY_SUNDAY_MORNING: u8 = 30;
        pub const AVAILABILITY_SUNDAY_LUNCH: u8 = 31;
        pub const AVAILABILITY_SUNDAY_TEA: u8 = 32;
        pub const AVAILABILITY_SUNDAY_EVENING: u8 = 33;
        pub const AVAILABILITY_SUNDAY_NIGHT: u8 = 34;
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ListSlot {
        pub id: u64,                      // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,                    // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],             // Offset 10..16 (6 bytes - Header Total: 16B)
        pub user_id: u64,                 // Offset 16..24 (8 bytes)
        pub start_time: u16,              // Offset 24..26 (2 bytes - minutes from midnight, u16::MAX unset)
        pub end_time: u16,                // Offset 26..28 (2 bytes)
        pub duration_mins: u16,           // Offset 28..30 (2 bytes)
        pub earliest_start: u16,          // Offset 30..32 (2 bytes)
        pub latest_start: u16,            // Offset 32..34 (2 bytes)
        pub ideal_start: u16,             // Offset 34..36 (2 bytes)
        pub permissioned_from: u16,       // Offset 36..38 (2 bytes)
        pub permissioned_to: u16,         // Offset 38..40 (2 bytes)
        pub weight: u8,                   // Offset 40..41 (1 byte - u8::MAX unset)
        pub max_late_mins: u8,            // Offset 41..42 (1 byte)
        pub max_early_leave_min: u8,      // Offset 42..43 (1 byte)
        pub staffs_early_leave_count: u8, // Offset 43..44 (1 byte)
        pub staffs_required: u8,          // Offset 44..45 (1 byte)
        pub availability: u8,             // Offset 45..46 (1 byte)
        pub slot_type: u8,               // Offset 46..47 (1 byte)
        pub gender: u8,                   // Offset 47..48 (1 byte)
        _pad: [u8; 16],                   // Offset 48..64 (16 bytes)
    }

    impl ListSlot {
        pub const AVAILABILITY_MONDAY_MORNING: u8 = 0;
        pub const AVAILABILITY_MONDAY_LUNCH: u8 = 1;
        pub const AVAILABILITY_MONDAY_TEA: u8 = 2;
        pub const AVAILABILITY_MONDAY_EVENING: u8 = 3;
        pub const AVAILABILITY_MONDAY_NIGHT: u8 = 4;
        pub const AVAILABILITY_TUESDAY_MORNING: u8 = 5;
        pub const AVAILABILITY_TUESDAY_LUNCH: u8 = 6;
        pub const AVAILABILITY_TUESDAY_TEA: u8 = 7;
        pub const AVAILABILITY_TUESDAY_EVENING: u8 = 8;
        pub const AVAILABILITY_TUESDAY_NIGHT: u8 = 9;
        pub const AVAILABILITY_WEDNESDAY_MORNING: u8 = 10;
        pub const AVAILABILITY_WEDNESDAY_LUNCH: u8 = 11;
        pub const AVAILABILITY_WEDNESDAY_TEA: u8 = 12;
        pub const AVAILABILITY_WEDNESDAY_EVENING: u8 = 13;
        pub const AVAILABILITY_WEDNESDAY_NIGHT: u8 = 14;
        pub const AVAILABILITY_THURSDAY_MORNING: u8 = 15;
        pub const AVAILABILITY_THURSDAY_LUNCH: u8 = 16;
        pub const AVAILABILITY_THURSDAY_TEA: u8 = 17;
        pub const AVAILABILITY_THURSDAY_EVENING: u8 = 18;
        pub const AVAILABILITY_THURSDAY_NIGHT: u8 = 19;
        pub const AVAILABILITY_FRIDAY_MORNING: u8 = 20;
        pub const AVAILABILITY_FRIDAY_LUNCH: u8 = 21;
        pub const AVAILABILITY_FRIDAY_TEA: u8 = 22;
        pub const AVAILABILITY_FRIDAY_EVENING: u8 = 23;
        pub const AVAILABILITY_FRIDAY_NIGHT: u8 = 24;
        pub const AVAILABILITY_SATURDAY_MORNING: u8 = 25;
        pub const AVAILABILITY_SATURDAY_LUNCH: u8 = 26;
        pub const AVAILABILITY_SATURDAY_TEA: u8 = 27;
        pub const AVAILABILITY_SATURDAY_EVENING: u8 = 28;
        pub const AVAILABILITY_SATURDAY_NIGHT: u8 = 29;
        pub const AVAILABILITY_SUNDAY_MORNING: u8 = 30;
        pub const AVAILABILITY_SUNDAY_LUNCH: u8 = 31;
        pub const AVAILABILITY_SUNDAY_TEA: u8 = 32;
        pub const AVAILABILITY_SUNDAY_EVENING: u8 = 33;
        pub const AVAILABILITY_SUNDAY_NIGHT: u8 = 34;
        pub const AVAILABILITY_NOT_AVAILABLE: u8 = 35;
        pub const MASK_AVAILABILITY_NOT_AVAILABLE: u8 = 0x80;

        pub const SLOT_TYPE_BREAKFAST30: u8 = 0;
        pub const SLOT_TYPE_BREAKFAST45: u8 = 1;
        pub const SLOT_TYPE_BREAKFAST60: u8 = 2;
        pub const SLOT_TYPE_LUNCH30: u8 = 3;
        pub const SLOT_TYPE_LUNCH45: u8 = 4;
        pub const SLOT_TYPE_LUNCH60: u8 = 5;
        pub const SLOT_TYPE_TEA30: u8 = 6;
        pub const SLOT_TYPE_TEA45: u8 = 7;
        pub const SLOT_TYPE_TEA60: u8 = 8;
        pub const SLOT_TYPE_BEDTIME30: u8 = 9;
        pub const SLOT_TYPE_BEDTIME45: u8 = 10;
        pub const SLOT_TYPE_BEDTIME60: u8 = 11;
        pub const SLOT_TYPE_LONG_HOURS: u8 = 12;
        pub const SLOT_TYPE_WAKING_NIGHT: u8 = 13;
        pub const SLOT_TYPE_LIVE_IN: u8 = 14;

        pub const GENDER_FEMALE: u8 = 0;
        pub const GENDER_MALE: u8 = 1;
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ListWeight {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,                // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],         // Offset 10..16 (6 bytes - Header Total: 16B)
        pub weight_penalty_uncovered_high_priority_multiplier: f64, // Offset 16..24 (8 bytes)
        pub weight_min_same_client_gap_mins: i32,      // Offset 24..28 (4 bytes)
        pub weight_penalty_non_preferred_worker: i32,  // Offset 28..32 (4 bytes)
        pub weight_penalty_partial_double_up: i32,     // Offset 32..36 (4 bytes)
        pub weight_penalty_per_minute_early_leave: i32, // Offset 36..40 (4 bytes)
        pub weight_penalty_per_minute_late: i32,       // Offset 40..44 (4 bytes)
        pub weight_penalty_per_minute_permissioned_stretch: i32, // Offset 44..48 (4 bytes)
        pub weight_penalty_per_minute_start_moved: i32, // Offset 48..52 (4 bytes)
        pub weight_penalty_per_minute_travel: i32,     // Offset 52..56 (4 bytes)
        pub weight_penalty_per_taxi_journey: i32,      // Offset 56..60 (4 bytes)
        pub weight_penalty_uncovered_visit: i32,       // Offset 60..64 (4 bytes)
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ListShift {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,                // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],         // Offset 10..16 (6 bytes - Header Total: 16B)
        pub rota_id: u64,             // Offset 16..24 (8 bytes)
        pub staff_id: u64,            // Offset 24..32 (8 bytes)
        pub slot_id: u64,            // Offset 32..40 (8 bytes)
        pub start_time: u32,          // Offset 40..44 (4 bytes)
        pub end_time: u32,            // Offset 44..48 (4 bytes)
        pub status: u8,               // Offset 48..49 (1 byte)
        _pad: [u8; 15],               // Offset 49..64 (15 bytes)
    }

    impl ListShift {
        pub const STATUS_FALSE: u8 = 0;
        pub const STATUS_TRUE: u8 = 1;
    }
}

pub mod chat {
    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ListPost {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,                // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],         // Offset 10..16 (6 bytes - Header Total: 16B)
        pub user_id: u64,             // Offset 16..24 (8 bytes)
        pub body_id: u64,             // Offset 24..32 (8 bytes)
        _pad: [u8; 32],               // Offset 32..64 (32 bytes)
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ListBody {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,                // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],         // Offset 10..16 (6 bytes - Header Total: 16B)
        pub text: [u8; 40],           // Offset 16..56 (40 bytes)
        _pad: [u8; 8],                // Offset 56..64 (8 bytes)
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ListReply {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,                // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],         // Offset 10..16 (6 bytes - Header Total: 16B)
        pub post_id: u64,             // Offset 16..24 (8 bytes)
        pub user_id: u64,             // Offset 24..32 (8 bytes)
        pub body_id: u64,             // Offset 32..40 (8 bytes)
        _pad: [u8; 24],               // Offset 40..64 (24 bytes)
    }
}

pub mod geo {
    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ListGeo {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,                // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],         // Offset 10..16 (6 bytes - Header Total: 16B)
        pub lat: f64,                 // Offset 16..24 (8 bytes)
        pub long: f64,                // Offset 24..32 (8 bytes)
        pub country: [u8; 2],         // Offset 32..34 (2 bytes)
        pub postcode: [u8; 10],       // Offset 34..44 (10 bytes)
        _pad: [u8; 20],               // Offset 44..64 (20 bytes)
    }
}



pub mod music {
    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ListAsset {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,                // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],         // Offset 10..16 (6 bytes - Header Total: 16B)
        pub user_id: u64,             // Offset 16..24 (8 bytes)
        pub asset_type: u8,           // Offset 24..25 (1 byte)
        pub name: [u8; 39],           // Offset 25..64 (39 bytes)
    }

    impl ListAsset {
        pub const ASSET_TYPE_SONG: u8 = 0;
        pub const ASSET_TYPE_INSTRUMENTAL: u8 = 1;
        pub const ASSET_TYPE_FRONT_COVER: u8 = 2;
        pub const ASSET_TYPE_PROTAGONIST: u8 = 3;
        pub const ASSET_TYPE_SCENE: u8 = 4;
        pub const ASSET_TYPE_VIDEO: u8 = 5;
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ListAssetLink {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,                // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],         // Offset 10..16 (6 bytes - Header Total: 16B)
        pub a_id: u64,                // Offset 16..24 (8 bytes)
        pub b_id: u64,                // Offset 24..32 (8 bytes)
        _pad: [u8; 32],               // Offset 32..64 (32 bytes)
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ListLyrics {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,                // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],         // Offset 10..16 (6 bytes - Header Total: 16B)
        pub asset_id: u64,            // Offset 16..24 (8 bytes)
        pub lyrics_id: u64,           // Offset 24..32 (8 bytes)
        _pad: [u8; 32],               // Offset 32..64 (32 bytes)
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ListLine {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,                // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],         // Offset 10..16 (6 bytes - Header Total: 16B)
        pub lyrics_id: u64,           // Offset 16..24 (8 bytes)
        pub text: [u8; 16],           // Offset 24..40 (16 bytes)
        _pad: [u8; 24],               // Offset 40..64 (24 bytes)
    }
}

pub mod user {
    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ListOrg {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,                // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],         // Offset 10..16 (6 bytes - Header Total: 16B)
        pub name: [u8; 48],           // Offset 16..64 (48 bytes)
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ListId {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,                // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],         // Offset 10..16 (6 bytes - Header Total: 16B)
        pub user_type: u8,            // Offset 16..17 (1 byte)
        pub password: [u8; 32],       // Offset 17..49 (32 bytes)
        _pad: [u8; 15],               // Offset 49..64 (15 bytes)
    }

    impl ListId {
        pub const USER_TYPE_SERVICE_USER: u8 = 0;
        pub const USER_TYPE_STAFF: u8 = 1;
        pub const USER_TYPE_CANDIDATE: u8 = 2;
        pub const USER_TYPE_MANAGEMENT: u8 = 3;
        pub const USER_TYPE_COMPANY: u8 = 4;
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ListOrgLink {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,                // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],         // Offset 10..16 (6 bytes - Header Total: 16B)
        pub org_id: u64,              // Offset 16..24 (8 bytes)
        pub b_id: u64,                // Offset 24..32 (8 bytes)
        pub b_kind: u8,               // Offset 32..33 (1 byte)
        _pad: [u8; 31],               // Offset 33..64 (31 bytes)
    }

    impl ListOrgLink {
        pub const B_KIND_USER: u8 = 0;
        pub const B_KIND_SHIFT: u8 = 1;
        pub const B_KIND_WHITELIST: u8 = 2;
        pub const B_KIND_ROTA: u8 = 3;
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ListPersonal {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,                // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],         // Offset 10..16 (6 bytes - Header Total: 16B)
        pub user_id: u64,             // Offset 16..24 (8 bytes - the ListId this belongs to)
        pub date_of_birth: u16,       // Offset 24..26 (2 bytes - date of birth bitmask)
        pub gender: u8,               // Offset 26..27 (1 byte)
        pub first_name: [u8; 12],     // Offset 27..39 (12 bytes)
        pub last_name: [u8; 12],      // Offset 39..51 (12 bytes)
        _pad: [u8; 13],               // Offset 51..64 (13 bytes)
    }

    impl ListPersonal {
        pub const GENDER_FEMALE: u8 = 0;
        pub const GENDER_MALE: u8 = 1;

        pub const DATE_OF_BIRTH_YEAR_FROM: u16 = 1900;
        pub const SHIFT_DATE_OF_BIRTH_MONTH: u16 = 5;
        pub const SHIFT_DATE_OF_BIRTH_YEAR: u16 = 9;
        pub const MASK_DATE_OF_BIRTH_DAY: u16 = 0x1F;
        pub const MASK_DATE_OF_BIRTH_MONTH: u16 = 0xF << Self::SHIFT_DATE_OF_BIRTH_MONTH;
        pub const MASK_DATE_OF_BIRTH_YEAR: u16 = 0x7F << Self::SHIFT_DATE_OF_BIRTH_YEAR;
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ListMeta {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,                // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],         // Offset 10..16 (6 bytes - Header Total: 16B)
        pub user_id: u64,             // Offset 16..24 (8 bytes - the ListId this belongs to)
        pub availability: u64,        // Offset 24..32 (8 bytes)
        pub break_mins: u16,          // Offset 32..34 (2 bytes)
        pub break_required_after_mins: u16, // Offset 34..36 (2 bytes)
        pub transport: u8,            // Offset 36..37 (1 byte)
        pub distinct_staff_per_day: u8, // Offset 37..38 (1 byte)
        pub staff_call_per_day: u8,   // Offset 38..39 (1 byte)
        pub username: [u8; 12],       // Offset 39..51 (12 bytes)
        _pad: [u8; 13],               // Offset 51..64 (13 bytes)
    }

    impl ListMeta {
        pub const AVAILABILITY_MONDAY_MORNING: u64 = 1 << 0;
        pub const AVAILABILITY_MONDAY_LUNCH: u64 = 1 << 1;
        pub const AVAILABILITY_MONDAY_TEA: u64 = 1 << 2;
        pub const AVAILABILITY_MONDAY_EVENING: u64 = 1 << 3;
        pub const AVAILABILITY_MONDAY_NIGHT: u64 = 1 << 4;
        pub const AVAILABILITY_TUESDAY_MORNING: u64 = 1 << 5;
        pub const AVAILABILITY_TUESDAY_LUNCH: u64 = 1 << 6;
        pub const AVAILABILITY_TUESDAY_TEA: u64 = 1 << 7;
        pub const AVAILABILITY_TUESDAY_EVENING: u64 = 1 << 8;
        pub const AVAILABILITY_TUESDAY_NIGHT: u64 = 1 << 9;
        pub const AVAILABILITY_WEDNESDAY_MORNING: u64 = 1 << 10;
        pub const AVAILABILITY_WEDNESDAY_LUNCH: u64 = 1 << 11;
        pub const AVAILABILITY_WEDNESDAY_TEA: u64 = 1 << 12;
        pub const AVAILABILITY_WEDNESDAY_EVENING: u64 = 1 << 13;
        pub const AVAILABILITY_WEDNESDAY_NIGHT: u64 = 1 << 14;
        pub const AVAILABILITY_THURSDAY_MORNING: u64 = 1 << 15;
        pub const AVAILABILITY_THURSDAY_LUNCH: u64 = 1 << 16;
        pub const AVAILABILITY_THURSDAY_TEA: u64 = 1 << 17;
        pub const AVAILABILITY_THURSDAY_EVENING: u64 = 1 << 18;
        pub const AVAILABILITY_THURSDAY_NIGHT: u64 = 1 << 19;
        pub const AVAILABILITY_FRIDAY_MORNING: u64 = 1 << 20;
        pub const AVAILABILITY_FRIDAY_LUNCH: u64 = 1 << 21;
        pub const AVAILABILITY_FRIDAY_TEA: u64 = 1 << 22;
        pub const AVAILABILITY_FRIDAY_EVENING: u64 = 1 << 23;
        pub const AVAILABILITY_FRIDAY_NIGHT: u64 = 1 << 24;
        pub const AVAILABILITY_SATURDAY_MORNING: u64 = 1 << 25;
        pub const AVAILABILITY_SATURDAY_LUNCH: u64 = 1 << 26;
        pub const AVAILABILITY_SATURDAY_TEA: u64 = 1 << 27;
        pub const AVAILABILITY_SATURDAY_EVENING: u64 = 1 << 28;
        pub const AVAILABILITY_SATURDAY_NIGHT: u64 = 1 << 29;
        pub const AVAILABILITY_SUNDAY_MORNING: u64 = 1 << 30;
        pub const AVAILABILITY_SUNDAY_LUNCH: u64 = 1 << 31;
        pub const AVAILABILITY_SUNDAY_TEA: u64 = 1 << 32;
        pub const AVAILABILITY_SUNDAY_EVENING: u64 = 1 << 33;
        pub const AVAILABILITY_SUNDAY_NIGHT: u64 = 1 << 34;

        pub const AVAILABILITY_MONDAY: u64 = 0x1F << 0;
        pub const AVAILABILITY_TUESDAY: u64 = 0x1F << 5;
        pub const AVAILABILITY_WEDNESDAY: u64 = 0x1F << 10;
        pub const AVAILABILITY_THURSDAY: u64 = 0x1F << 15;
        pub const AVAILABILITY_FRIDAY: u64 = 0x1F << 20;
        pub const AVAILABILITY_SATURDAY: u64 = 0x1F << 25;
        pub const AVAILABILITY_SUNDAY: u64 = 0x1F << 30;

        pub const TRANSPORT_PUBLIC: u8 = 0;
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ListAddress {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,                // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],         // Offset 10..16 (6 bytes - Header Total: 16B)
        pub user_id: u64,             // Offset 16..24 (8 bytes - the ListId this belongs to)
        pub address1: [u8; 12],       // Offset 24..36 (12 bytes)
        pub address2: [u8; 10],       // Offset 36..46 (10 bytes)
        pub town: [u8; 8],            // Offset 46..54 (8 bytes)
        pub postcode: [u8; 8],        // Offset 54..62 (8 bytes)
        pub country: [u8; 2],         // Offset 62..64 (2 bytes)
    }
}


