pub mod care {
    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ListOrgRotaShift {
        pub org_id: u64,                  // Offset 0..8   (8 bytes - the rota being assigned)
        _pad: [u8; 56],               // Offset 8..64  (56 bytes)
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct GetRotaShift {
        pub assigned_to_id: u64,                  // Offset 0..8   (8 bytes)
        _pad: [u8; 56],               // Offset 8..64  (56 bytes)
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct GetShift {
        pub shift_id: u64,                  // Offset 0..8   (8 bytes)
        _pad: [u8; 56],               // Offset 8..64  (56 bytes)
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ListOrgWhitelist {
        pub org_id: u64,                  // Offset 0..8   (8 bytes)
        _pad: [u8; 56],               // Offset 8..64  (56 bytes)
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ListServiceUserShift {
        pub service_user_id: u64,                  // Offset 0..8   (8 bytes - the service user)
        _pad: [u8; 56],               // Offset 8..64  (56 bytes)
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ListOrgShift {
        pub org_id: u64,                  // Offset 0..8   (8 bytes - the service user)
        _pad: [u8; 56],               // Offset 8..64  (56 bytes)
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct SolveRota {
        pub id: u64,                  // Offset 0..8   (8 bytes)
        pub availability: u64,        // Offset 8..16  (8 bytes)
        _pad: [u8; 48],               // Offset 16..64 (48 bytes)
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct GetRota {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub user_id: u64,             // Offset 8..16  (8 bytes)
        pub assigned_to_id: u64,      // Offset 16..24 (8 bytes)
        pub shift_id: u64,            // Offset 24..32 (8 bytes)
        _pad: [u8; 32],               // Offset 32..64 (32 bytes)
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ListMyRotaShift  {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub service_user_id: u64,     // Offset 8..16  (8 bytes)
        pub parent_id: u64,           // Offset 16..24 (8 bytes)
        pub staff1_id: u64,           // Offset 24..32 (8 bytes)
        pub staff2_id: u64,           // Offset 32..40 (8 bytes)
        pub shift_id: u64,            // Offset 40..48 (8 bytes)
        _pad: [u8; 16],               // Offset 48..64 (16 bytes)
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CreateRota {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub note: [u8; 32],           // Offset 8..40  (32 bytes)
        _pad: [u8; 24],               // Offset 40..64 (24 bytes)
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ListNearbyShift {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub min: u32,                 // Offset 8..12  (4 bytes)
        pub max: u32,                 // Offset 12..16 (4 bytes)
        pub postcode: [u8; 10],       // Offset 16..26 (10 bytes)
        _pad: [u8; 38],               // Offset 26..64 (38 bytes)
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct UpdateShiftRule {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub earliest_start: u16,      // Offset 8..10  (2 bytes - minutes from midnight, u16::MAX unset)
        pub latest_start: u16,        // Offset 10..12 (2 bytes)
        pub ideal_start: u16,         // Offset 12..14 (2 bytes)
        pub permissioned_from: u16,   // Offset 14..16 (2 bytes)
        pub permissioned_to: u16,     // Offset 16..18 (2 bytes)
        pub duration_mins: u16,       // Offset 18..20 (2 bytes)
        pub max_late_mins: u8,        // Offset 20..21 (1 byte - u8::MAX unset)
        pub weight: u8,               // Offset 21..22 (1 byte)
        pub max_early_leave_min: u8,  // Offset 22..23 (1 byte)
        pub staffs_early_leave_count: u8, // Offset 23..24 (1 byte)
        pub staffs_required: u8,      // Offset 24..25 (1 byte)
        pub availability: u8,         // Offset 25..26 (1 byte)
        pub shift_type: u8,           // Offset 26..27 (1 byte)
        pub gender: u8,               // Offset 27..28 (1 byte)
        _pad: [u8; 36],               // Offset 28..64 (36 bytes)
    }

    impl UpdateShiftRule {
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
        pub const AVAILABILITY_SUNDAY_NOT_AVAILABLE: u8 = 35;


        pub const SHIFT_TYPE_BREAKFAST30: u8 = 0;
        pub const SHIFT_TYPE_BREAKFAST45: u8 = 1;
        pub const SHIFT_TYPE_BREAKFAST60: u8 = 2;
        pub const SHIFT_TYPE_LUNCH30: u8 = 3;
        pub const SHIFT_TYPE_LUNCH45: u8 = 4;
        pub const SHIFT_TYPE_LUNCH60: u8 = 5;
        pub const SHIFT_TYPE_TEA30: u8 = 6;
        pub const SHIFT_TYPE_TEA45: u8 = 7;
        pub const SHIFT_TYPE_TEA60: u8 = 8;
        pub const SHIFT_TYPE_BEDTIME30: u8 = 9;
        pub const SHIFT_TYPE_BEDTIME45: u8 = 10;
        pub const SHIFT_TYPE_BEDTIME60: u8 = 11;
        pub const SHIFT_TYPE_LONG_HOURS: u8 = 12;
        pub const SHIFT_TYPE_WAKING_NIGHT: u8 = 13;
        pub const SHIFT_TYPE_LIVE_IN: u8 = 14;

        pub const GENDER_FEMALE: u8 = 0;
        pub const GENDER_MALE: u8 = 1;
    }
}

pub mod chat {
    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ListPostReply {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub post_id: u64,             // Offset 8..16  (8 bytes)
        pub user_id: u64,             // Offset 16..24 (8 bytes)
        pub body_id: u64,             // Offset 24..32 (8 bytes)
        _pad: [u8; 32],               // Offset 32..64 (32 bytes)
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ListUserPost {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub user_id: u64,             // Offset 8..16  (8 bytes)
        pub body_id: u64,             // Offset 16..24 (8 bytes)
        _pad: [u8; 40],               // Offset 24..64 (40 bytes)
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CreatePost {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub body_id: u64,             // Offset 8..16  (8 bytes)
        _pad: [u8; 48],               // Offset 16..64 (48 bytes)
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CreateReply {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub post_id: u64,             // Offset 8..16  (8 bytes)
        pub body_id: u64,             // Offset 16..24 (8 bytes)
        _pad: [u8; 40],               // Offset 24..64 (40 bytes)
    }
}

pub mod geo {
    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct GetGeo {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub country: [u8; 2],         // Offset 8..10  (2 bytes)
        pub postcode: [u8; 10],       // Offset 10..20 (10 bytes)
        _pad: [u8; 44],               // Offset 20..64 (44 bytes)
    }
}

pub mod music {
    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CreateLyrics {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub asset_id: u64,            // Offset 8..16  (8 bytes)
        pub lyrics_id: u64,           // Offset 16..24 (8 bytes)
        _pad: [u8; 40],               // Offset 24..64 (40 bytes)
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CreateAssetLink {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub a_id: u64,                // Offset 8..16  (8 bytes)
        pub b_id: u64,                // Offset 16..24 (8 bytes)
        _pad: [u8; 40],               // Offset 24..64 (40 bytes)
    }
}

pub mod travel {
    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ComputeJourney {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub from_lat: f64,            // Offset 8..16  (8 bytes)
        pub from_long: f64,           // Offset 16..24 (8 bytes)
        pub to_lat: f64,              // Offset 24..32 (8 bytes)
        pub to_long: f64,             // Offset 32..40 (8 bytes)
        pub date: i32,                // Offset 40..44 (4 bytes)
        _pad: [u8; 20],               // Offset 44..64 (20 bytes)
    }
}

pub mod user {
    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CreateCompany {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub first_name: [u8; 16],     // Offset 8..24  (16 bytes)
        pub reason: [u8; 32],         // Offset 24..56 (32 bytes)
        _pad: [u8; 8],                // Offset 56..64 (8 bytes)
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CreateServiceUser {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub first_name: [u8; 16],     // Offset 8..24  (16 bytes)
        pub last_name: [u8; 16],      // Offset 24..40 (16 bytes)
        _pad: [u8; 24],               // Offset 40..64 (24 bytes)
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct UpdateDateOfBirth {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub date_of_birth: i32,       // Offset 8..12  (4 bytes)
        pub reason: [u8; 32],         // Offset 12..44 (32 bytes)
        _pad: [u8; 20],               // Offset 44..64 (20 bytes)
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct GetUser {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        _pad: [u8; 56],               // Offset 8..64  (56 bytes)
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct UpdateAddress {
        pub id: u64,                  // Offset 0..8   (8 bytes - Physical Slot ID)
        pub address1: [u8; 20],       // Offset 8..28  (20 bytes)
        pub address2: [u8; 10],       // Offset 28..38 (10 bytes)
        pub town: [u8; 8],            // Offset 38..46 (8 bytes)
        pub postcode: [u8; 8],        // Offset 46..54 (8 bytes)
        pub country: [u8; 2],         // Offset 54..56 (2 bytes)
        _pad: [u8; 8],                // Offset 56..64 (8 bytes)
    }
}
