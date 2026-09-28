pub mod care {
    use axum::body::Bytes;
    use axum::extract::State;
    use axum::http::StatusCode;
    use axum_extra::headers::authorization::Bearer;
    use axum_extra::headers::Authorization;
    use axum_extra::TypedHeader;

    use super::commands::serve::AppState;
    use super::db_service::DbService;
    use super::user::UserListOrgLink;
    use super::super::kind::KIND_USER_LIST_ORG_LINK;

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CareListDoc {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub user_id: u64,     // Offset 16..24 (8 bytes)
        pub b_id: u64,        // Offset 57..64 (7 bytes)
        pub doc_type: u8,     // Offset 24..25 (1 byte)
    }

    impl CareListDoc {
        pub const DOC_TYPE_SLOT: u8 = 0;

        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_USER_ID: u32 = 1;
        pub const FIELD_B_ID: u32 = 2;
        pub const FIELD_DOC_TYPE: u32 = 3;

        pub fn passes<T: PartialOrd>(ops: u64, field: u32, actual: T, wanted: T) -> bool {
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_GT => actual > wanted,
                Self::OP_GTE => actual >= wanted,
                Self::OP_LT => actual < wanted,
                Self::OP_LTE => actual <= wanted,
                _ => false,
            }
        }

        pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
            Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
                && Self::passes(ops, Self::FIELD_USER_ID, self.user_id, wanted.user_id)
                && Self::passes(ops, Self::FIELD_B_ID, self.b_id, wanted.b_id)
                && Self::passes(ops, Self::FIELD_DOC_TYPE, self.doc_type, wanted.doc_type)
        }

        pub fn list_doc(&mut self) {}

        pub fn post_list_doc(&mut self) {}

        pub fn put_list_doc(&mut self) {}

        pub fn patch_list_doc_user_id(&mut self) {}

        pub fn patch_list_doc_b_id(&mut self) {}

        pub fn patch_list_doc_doc_type(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CareListRota {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub user_id: u64,     // Offset 16..24 (8 bytes)
        pub second3: u8,      // Offset 24..25 (1 byte)
        pub note: [u8; 32],   // Offset 25..57 (32 bytes)
        _pad: [u8; 7],        // Offset 57..64 (7 bytes)
    }

    impl CareListRota {
        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;
        pub const OP_STARTS_WITH: u8 = 6;
        pub const OP_CONTAINS: u8 = 7;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_USER_ID: u32 = 1;
        pub const FIELD_SECOND3: u32 = 2;
        pub const FIELD_NOTE: u32 = 3;

        pub fn passes<T: PartialOrd>(ops: u64, field: u32, actual: T, wanted: T) -> bool {
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_GT => actual > wanted,
                Self::OP_GTE => actual >= wanted,
                Self::OP_LT => actual < wanted,
                Self::OP_LTE => actual <= wanted,
                _ => false,
            }
        }

        pub fn passes_text<const N: usize>(
            ops: u64,
            field: u32,
            actual: &[u8; N],
            wanted: &[u8; N],
        ) -> bool {
            let actual_len = match actual.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            let wanted_len = match wanted.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_STARTS_WITH => actual[..actual_len].starts_with(&wanted[..wanted_len]),
                Self::OP_CONTAINS => {
                    wanted_len == 0
                        || actual[..actual_len]
                            .windows(wanted_len)
                            .any(|window| window == &wanted[..wanted_len])
                }
                _ => false,
            }
        }

        pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
            Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
                && Self::passes(ops, Self::FIELD_USER_ID, self.user_id, wanted.user_id)
                && Self::passes(ops, Self::FIELD_SECOND3, self.second3, wanted.second3)
                && Self::passes_text(ops, Self::FIELD_NOTE, &self.note, &wanted.note)
        }

        pub fn list_rota(&mut self) {}

        pub fn post_list_rota(&mut self) {}

        pub fn put_list_rota(&mut self) {}

        pub fn patch_list_rota_user_id(&mut self) {}

        pub fn patch_list_rota_second3(&mut self) {}

        pub fn patch_list_rota_note(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CareListWhitelist {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub staff_id: u64,    // Offset 16..24 (8 bytes)
        pub b_id: u64,        // Offset 24..32 (8 bytes)
        pub b_kind: u8,       // Offset 32..33 (1 byte)
        _pad: [u8; 31],       // Offset 33..64 (31 bytes)
    }

    impl CareListWhitelist {
        pub const B_KIND_SHIFT: u8 = 0;
        pub const B_KIND_STAFF: u8 = 1;

        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_STAFF_ID: u32 = 1;
        pub const FIELD_B_ID: u32 = 2;
        pub const FIELD_B_KIND: u32 = 3;

        pub fn passes<T: PartialOrd>(ops: u64, field: u32, actual: T, wanted: T) -> bool {
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_GT => actual > wanted,
                Self::OP_GTE => actual >= wanted,
                Self::OP_LT => actual < wanted,
                Self::OP_LTE => actual <= wanted,
                _ => false,
            }
        }

        pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
            Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
                && Self::passes(ops, Self::FIELD_STAFF_ID, self.staff_id, wanted.staff_id)
                && Self::passes(ops, Self::FIELD_B_ID, self.b_id, wanted.b_id)
                && Self::passes(ops, Self::FIELD_B_KIND, self.b_kind, wanted.b_kind)
        }

        pub fn list_whitelist(&mut self) {}

        pub fn post_list_whitelist(&mut self) {}

        pub fn put_list_whitelist(&mut self) {}

        pub fn patch_list_whitelist_staff_id(&mut self) {}

        pub fn patch_list_whitelist_b_id(&mut self) {}

        pub fn patch_list_whitelist_b_kind(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CareListHoliday {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub staff_id: u64,    // Offset 16..24 (8 bytes)
        pub availability: u8, // Offset 24..25 (1 byte)
        pub is_on: u8,        // Offset 25..26 (1 byte)
        pub reason: [u8; 32], // Offset 26..58 (32 bytes)
        _pad: [u8; 6],        // Offset 58..64 (6 bytes)
    }

    impl CareListHoliday {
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

        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;
        pub const OP_STARTS_WITH: u8 = 6;
        pub const OP_CONTAINS: u8 = 7;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_STAFF_ID: u32 = 1;
        pub const FIELD_AVAILABILITY: u32 = 2;
        pub const FIELD_IS_ON: u32 = 3;
        pub const FIELD_REASON: u32 = 4;

        pub fn passes<T: PartialOrd>(ops: u64, field: u32, actual: T, wanted: T) -> bool {
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_GT => actual > wanted,
                Self::OP_GTE => actual >= wanted,
                Self::OP_LT => actual < wanted,
                Self::OP_LTE => actual <= wanted,
                _ => false,
            }
        }

        pub fn passes_text<const N: usize>(
            ops: u64,
            field: u32,
            actual: &[u8; N],
            wanted: &[u8; N],
        ) -> bool {
            let actual_len = match actual.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            let wanted_len = match wanted.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_STARTS_WITH => actual[..actual_len].starts_with(&wanted[..wanted_len]),
                Self::OP_CONTAINS => {
                    wanted_len == 0
                        || actual[..actual_len]
                            .windows(wanted_len)
                            .any(|window| window == &wanted[..wanted_len])
                }
                _ => false,
            }
        }

        pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
            Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
                && Self::passes(ops, Self::FIELD_STAFF_ID, self.staff_id, wanted.staff_id)
                && Self::passes(
                    ops,
                    Self::FIELD_AVAILABILITY,
                    self.availability,
                    wanted.availability,
                )
                && Self::passes(ops, Self::FIELD_IS_ON, self.is_on, wanted.is_on)
                && Self::passes_text(ops, Self::FIELD_REASON, &self.reason, &wanted.reason)
        }

        pub fn list_holiday(&mut self) {}

        pub fn post_list_holiday(&mut self) {}

        pub fn put_list_holiday(&mut self) {}

        pub fn patch_list_holiday_staff_id(&mut self) {}

        pub fn patch_list_holiday_availability(&mut self) {}

        pub fn patch_list_holiday_is_on(&mut self) {}

        pub fn patch_list_holiday_reason(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CareListSlot {
        pub id: u64,                      // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,                    // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],             // Offset 10..16 (6 bytes - Header Total: 16B)
        pub user_id: u64,                 // Offset 16..24 (8 bytes)
        pub start_time: u16, // Offset 24..26 (2 bytes - minutes from midnight, u16::MAX unset)
        pub end_time: u16,   // Offset 26..28 (2 bytes)
        pub duration_mins: u16, // Offset 28..30 (2 bytes)
        pub earliest_start: u16, // Offset 30..32 (2 bytes)
        pub latest_start: u16, // Offset 32..34 (2 bytes)
        pub ideal_start: u16, // Offset 34..36 (2 bytes)
        pub permissioned_from: u16, // Offset 36..38 (2 bytes)
        pub permissioned_to: u16, // Offset 38..40 (2 bytes)
        pub weight: u8,      // Offset 40..41 (1 byte - u8::MAX unset)
        pub max_late_mins: u8, // Offset 41..42 (1 byte)
        pub max_early_leave_min: u8, // Offset 42..43 (1 byte)
        pub staffs_early_leave_count: u8, // Offset 43..44 (1 byte)
        pub staffs_required: u8, // Offset 44..45 (1 byte)
        pub availability: u8, // Offset 45..46 (1 byte)
        pub slot_type: u8,   // Offset 46..47 (1 byte)
        pub gender: u8,      // Offset 47..48 (1 byte)
        _pad: [u8; 16],      // Offset 48..64 (16 bytes)
    }

    impl CareListSlot {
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

        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_USER_ID: u32 = 1;
        pub const FIELD_START_TIME: u32 = 2;
        pub const FIELD_END_TIME: u32 = 3;
        pub const FIELD_DURATION_MINS: u32 = 4;
        pub const FIELD_EARLIEST_START: u32 = 5;
        pub const FIELD_LATEST_START: u32 = 6;
        pub const FIELD_IDEAL_START: u32 = 7;
        pub const FIELD_PERMISSIONED_FROM: u32 = 8;
        pub const FIELD_PERMISSIONED_TO: u32 = 9;
        pub const FIELD_WEIGHT: u32 = 10;
        pub const FIELD_MAX_LATE_MINS: u32 = 11;
        pub const FIELD_MAX_EARLY_LEAVE_MIN: u32 = 12;
        pub const FIELD_STAFFS_EARLY_LEAVE_COUNT: u32 = 13;
        pub const FIELD_STAFFS_REQUIRED: u32 = 14;
        pub const FIELD_AVAILABILITY: u32 = 15;
        pub const FIELD_SLOT_TYPE: u32 = 16;
        pub const FIELD_GENDER: u32 = 17;

        pub fn passes<T: PartialOrd>(ops: u64, field: u32, actual: T, wanted: T) -> bool {
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_GT => actual > wanted,
                Self::OP_GTE => actual >= wanted,
                Self::OP_LT => actual < wanted,
                Self::OP_LTE => actual <= wanted,
                _ => false,
            }
        }

        pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
            Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
                && Self::passes(ops, Self::FIELD_USER_ID, self.user_id, wanted.user_id)
                && Self::passes(
                    ops,
                    Self::FIELD_START_TIME,
                    self.start_time,
                    wanted.start_time,
                )
                && Self::passes(ops, Self::FIELD_END_TIME, self.end_time, wanted.end_time)
                && Self::passes(
                    ops,
                    Self::FIELD_DURATION_MINS,
                    self.duration_mins,
                    wanted.duration_mins,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_EARLIEST_START,
                    self.earliest_start,
                    wanted.earliest_start,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_LATEST_START,
                    self.latest_start,
                    wanted.latest_start,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_IDEAL_START,
                    self.ideal_start,
                    wanted.ideal_start,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_PERMISSIONED_FROM,
                    self.permissioned_from,
                    wanted.permissioned_from,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_PERMISSIONED_TO,
                    self.permissioned_to,
                    wanted.permissioned_to,
                )
                && Self::passes(ops, Self::FIELD_WEIGHT, self.weight, wanted.weight)
                && Self::passes(
                    ops,
                    Self::FIELD_MAX_LATE_MINS,
                    self.max_late_mins,
                    wanted.max_late_mins,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_MAX_EARLY_LEAVE_MIN,
                    self.max_early_leave_min,
                    wanted.max_early_leave_min,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_STAFFS_EARLY_LEAVE_COUNT,
                    self.staffs_early_leave_count,
                    wanted.staffs_early_leave_count,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_STAFFS_REQUIRED,
                    self.staffs_required,
                    wanted.staffs_required,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_AVAILABILITY,
                    self.availability,
                    wanted.availability,
                )
                && Self::passes(ops, Self::FIELD_SLOT_TYPE, self.slot_type, wanted.slot_type)
                && Self::passes(ops, Self::FIELD_GENDER, self.gender, wanted.gender)
        }

        pub fn list_slot(&mut self) {}

        pub fn get_list_slot(&mut self) {}

        pub fn post_list_slot(&mut self) {}

        pub fn put_list_slot(&mut self) {}

        pub fn patch_list_slot_user_id(&mut self) {}

        pub fn patch_list_slot_start_time(&mut self) {}

        pub fn patch_list_slot_end_time(&mut self) {}

        pub fn patch_list_slot_duration_mins(&mut self) {}

        pub fn patch_list_slot_earliest_start(&mut self) {}

        pub fn patch_list_slot_latest_start(&mut self) {}

        pub fn patch_list_slot_ideal_start(&mut self) {}

        pub fn patch_list_slot_permissioned_from(&mut self) {}

        pub fn patch_list_slot_permissioned_to(&mut self) {}

        pub fn patch_list_slot_weight(&mut self) {}

        pub fn patch_list_slot_max_late_mins(&mut self) {}

        pub fn patch_list_slot_max_early_leave_min(&mut self) {}

        pub fn patch_list_slot_staffs_early_leave_count(&mut self) {}

        pub fn patch_list_slot_staffs_required(&mut self) {}

        pub fn patch_list_slot_availability(&mut self) {}

        pub fn patch_list_slot_slot_type(&mut self) {}

        pub fn patch_list_slot_gender(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CareListWeight {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub weight_penalty_uncovered_high_priority_multiplier: f64, // Offset 16..24 (8 bytes)
        pub weight_min_same_client_gap_mins: i32, // Offset 24..28 (4 bytes)
        pub weight_penalty_non_preferred_worker: i32, // Offset 28..32 (4 bytes)
        pub weight_penalty_partial_double_up: i32, // Offset 32..36 (4 bytes)
        pub weight_penalty_per_minute_early_leave: i32, // Offset 36..40 (4 bytes)
        pub weight_penalty_per_minute_late: i32, // Offset 40..44 (4 bytes)
        pub weight_penalty_per_minute_permissioned_stretch: i32, // Offset 44..48 (4 bytes)
        pub weight_penalty_per_minute_start_moved: i32, // Offset 48..52 (4 bytes)
        pub weight_penalty_per_minute_travel: i32, // Offset 52..56 (4 bytes)
        pub weight_penalty_per_taxi_journey: i32, // Offset 56..60 (4 bytes)
        pub weight_penalty_uncovered_visit: i32, // Offset 60..64 (4 bytes)
    }

    impl CareListWeight {
        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_WEIGHT_PENALTY_UNCOVERED_HIGH_PRIORITY_MULTIPLIER: u32 = 1;
        pub const FIELD_WEIGHT_MIN_SAME_CLIENT_GAP_MINS: u32 = 2;
        pub const FIELD_WEIGHT_PENALTY_NON_PREFERRED_WORKER: u32 = 3;
        pub const FIELD_WEIGHT_PENALTY_PARTIAL_DOUBLE_UP: u32 = 4;
        pub const FIELD_WEIGHT_PENALTY_PER_MINUTE_EARLY_LEAVE: u32 = 5;
        pub const FIELD_WEIGHT_PENALTY_PER_MINUTE_LATE: u32 = 6;
        pub const FIELD_WEIGHT_PENALTY_PER_MINUTE_PERMISSIONED_STRETCH: u32 = 7;
        pub const FIELD_WEIGHT_PENALTY_PER_MINUTE_START_MOVED: u32 = 8;
        pub const FIELD_WEIGHT_PENALTY_PER_MINUTE_TRAVEL: u32 = 9;
        pub const FIELD_WEIGHT_PENALTY_PER_TAXI_JOURNEY: u32 = 10;
        pub const FIELD_WEIGHT_PENALTY_UNCOVERED_VISIT: u32 = 11;

        pub fn passes<T: PartialOrd>(ops: u64, field: u32, actual: T, wanted: T) -> bool {
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_GT => actual > wanted,
                Self::OP_GTE => actual >= wanted,
                Self::OP_LT => actual < wanted,
                Self::OP_LTE => actual <= wanted,
                _ => false,
            }
        }

        pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
            Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
                && Self::passes(
                    ops,
                    Self::FIELD_WEIGHT_PENALTY_UNCOVERED_HIGH_PRIORITY_MULTIPLIER,
                    self.weight_penalty_uncovered_high_priority_multiplier,
                    wanted.weight_penalty_uncovered_high_priority_multiplier,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_WEIGHT_MIN_SAME_CLIENT_GAP_MINS,
                    self.weight_min_same_client_gap_mins,
                    wanted.weight_min_same_client_gap_mins,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_WEIGHT_PENALTY_NON_PREFERRED_WORKER,
                    self.weight_penalty_non_preferred_worker,
                    wanted.weight_penalty_non_preferred_worker,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_WEIGHT_PENALTY_PARTIAL_DOUBLE_UP,
                    self.weight_penalty_partial_double_up,
                    wanted.weight_penalty_partial_double_up,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_WEIGHT_PENALTY_PER_MINUTE_EARLY_LEAVE,
                    self.weight_penalty_per_minute_early_leave,
                    wanted.weight_penalty_per_minute_early_leave,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_WEIGHT_PENALTY_PER_MINUTE_LATE,
                    self.weight_penalty_per_minute_late,
                    wanted.weight_penalty_per_minute_late,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_WEIGHT_PENALTY_PER_MINUTE_PERMISSIONED_STRETCH,
                    self.weight_penalty_per_minute_permissioned_stretch,
                    wanted.weight_penalty_per_minute_permissioned_stretch,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_WEIGHT_PENALTY_PER_MINUTE_START_MOVED,
                    self.weight_penalty_per_minute_start_moved,
                    wanted.weight_penalty_per_minute_start_moved,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_WEIGHT_PENALTY_PER_MINUTE_TRAVEL,
                    self.weight_penalty_per_minute_travel,
                    wanted.weight_penalty_per_minute_travel,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_WEIGHT_PENALTY_PER_TAXI_JOURNEY,
                    self.weight_penalty_per_taxi_journey,
                    wanted.weight_penalty_per_taxi_journey,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_WEIGHT_PENALTY_UNCOVERED_VISIT,
                    self.weight_penalty_uncovered_visit,
                    wanted.weight_penalty_uncovered_visit,
                )
        }

        pub fn list_weight(&mut self) {}

        pub fn post_list_weight(&mut self) {}

        pub fn put_list_weight(&mut self) {}

        pub fn patch_list_weight_weight_penalty_uncovered_high_priority_multiplier(&mut self) {}

        pub fn patch_list_weight_weight_min_same_client_gap_mins(&mut self) {}

        pub fn patch_list_weight_weight_penalty_non_preferred_worker(&mut self) {}

        pub fn patch_list_weight_weight_penalty_partial_double_up(&mut self) {}

        pub fn patch_list_weight_weight_penalty_per_minute_early_leave(&mut self) {}

        pub fn patch_list_weight_weight_penalty_per_minute_late(&mut self) {}

        pub fn patch_list_weight_weight_penalty_per_minute_permissioned_stretch(&mut self) {}

        pub fn patch_list_weight_weight_penalty_per_minute_start_moved(&mut self) {}

        pub fn patch_list_weight_weight_penalty_per_minute_travel(&mut self) {}

        pub fn patch_list_weight_weight_penalty_per_taxi_journey(&mut self) {}

        pub fn patch_list_weight_weight_penalty_uncovered_visit(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CareListShift {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub rota_id: u64,     // Offset 16..24 (8 bytes)
        pub staff_id: u64,    // Offset 24..32 (8 bytes)
        pub slot_id: u64,     // Offset 32..40 (8 bytes)
        pub start_time: u32,  // Offset 40..44 (4 bytes)
        pub end_time: u32,    // Offset 44..48 (4 bytes)
        pub status: u8,       // Offset 48..49 (1 byte)
        _pad: [u8; 15],       // Offset 49..64 (15 bytes)
    }

    impl CareListShift {
        pub const STATUS_FALSE: u8 = 0;
        pub const STATUS_TRUE: u8 = 1;

        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_ROTA_ID: u32 = 1;
        pub const FIELD_STAFF_ID: u32 = 2;
        pub const FIELD_SLOT_ID: u32 = 3;
        pub const FIELD_START_TIME: u32 = 4;
        pub const FIELD_END_TIME: u32 = 5;
        pub const FIELD_STATUS: u32 = 6;

        pub fn passes<T: PartialOrd>(ops: u64, field: u32, actual: T, wanted: T) -> bool {
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_GT => actual > wanted,
                Self::OP_GTE => actual >= wanted,
                Self::OP_LT => actual < wanted,
                Self::OP_LTE => actual <= wanted,
                _ => false,
            }
        }

        pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
            Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
                && Self::passes(ops, Self::FIELD_ROTA_ID, self.rota_id, wanted.rota_id)
                && Self::passes(ops, Self::FIELD_STAFF_ID, self.staff_id, wanted.staff_id)
                && Self::passes(ops, Self::FIELD_SLOT_ID, self.slot_id, wanted.slot_id)
                && Self::passes(
                    ops,
                    Self::FIELD_START_TIME,
                    self.start_time,
                    wanted.start_time,
                )
                && Self::passes(ops, Self::FIELD_END_TIME, self.end_time, wanted.end_time)
                && Self::passes(ops, Self::FIELD_STATUS, self.status, wanted.status)
        }

        pub fn list_shift(&mut self) {}

        pub fn get_list_shift(&mut self) {}

        pub fn post_list_shift(&mut self) {}

        pub fn put_list_shift(&mut self) {}

        pub fn patch_list_shift_rota_id(&mut self) {}

        pub fn patch_list_shift_staff_id(&mut self) {}

        pub fn patch_list_shift_slot_id(&mut self) {}

        pub fn patch_list_shift_start_time(&mut self) {}

        pub fn patch_list_shift_end_time(&mut self) {}

        pub fn patch_list_shift_status(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CareSolveRotaDto {
        pub id: u64,
        pub availability: u64,
        _pad: [u8; 48],
    }

    impl CareSolveRotaDto {
        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_solve_rota(
            State(state): State<AppState>,
            TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
            body: Bytes,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            let span = tracing::Span::current();
            if body.len() != 64 {
                span.record("status", 400).record("message", tracing::field::display(format_args!("PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride, got {}", body.len())));
                return Err((StatusCode::BAD_REQUEST, "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride"));
            }
            let care_solve_rota_dto: CareSolveRotaDto = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const CareSolveRotaDto) };
            let user = super::user::middleware::require(state.database.as_ref(), bearer.token(), &span, super::user::UserListId::MASK_USER_TYPE_MANAGEMENT,"only management may solve a rota").await?;
            let mut wanted: UserListOrgLink = unsafe { std::mem::zeroed() };
            wanted.b_id = user.id;
            wanted.b_kind = UserListOrgLink::B_KIND_USER;
            let mut found: [std::mem::MaybeUninit<UserListOrgLink>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let count = state
                .database
                .filter1000(
                    KIND_USER_LIST_ORG_LINK,
                    |org_link: &UserListOrgLink| org_link.passes_filter(&wanted, (UserListOrgLink::OP_EQ as u64) << (3 * UserListOrgLink::FIELD_B_ID) | (UserListOrgLink::OP_EQ as u64) << (3 * UserListOrgLink::FIELD_B_KIND)),
                    &mut found,
                )
                .await
                .map_err(|error| {
                    span.record("status", 500).record("message", error);
                    (StatusCode::INTERNAL_SERVER_ERROR, error)
                })?;
            let org_id = found[..count].first().map(|org_link| unsafe { org_link.assume_init_read() }.org_id).ok_or_else(|| {
                span.record("status", 403).record("message", "only management may solve a rota");
                (StatusCode::FORBIDDEN, "only management may solve a rota")
            })?;
            let rota_shifts = Self::handle_solve_rota(
                state.database.as_ref(),
                state.database.as_ref(),
                state.database.as_ref(),
                state.database.as_ref(),
                state.database.as_ref(),
                state.database.as_ref(),
                state.database.as_ref(),
                state.database.as_ref(),
                state.database.as_ref(),
                state.database.as_ref(),
                &state.motis_url,
                org_id,
                care_solve_rota_dto.id,
                care_solve_rota_dto.availability,
                state.weight_solver_max_seconds,
                state.weight_solver_workers,
            )
            .await
            .map_err(|error| {
                span.record("status", 500).record("message", error);
                (StatusCode::INTERNAL_SERVER_ERROR, error)
            })?;
            span.record("status", 200);
            let bytes = unsafe { std::slice::from_raw_parts(rota_shifts.as_ptr() as *const u8, rota_shifts.len() * 64) };
            Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
        }

        pub async fn handle_solve_rota(
            shift_db_service: &impl DbService,
            whitelist_db_service: &impl DbService,
            holiday_db_service: &impl DbService,
            rota_shift_db_service: &impl DbService,
            org_link_db_service: &impl DbService,
            address_db_service: &impl DbService,
            personal_db_service: &impl DbService,
            meta_db_service: &impl DbService,
            weight_db_service: &impl DbService,
            geo_db_service: &impl DbService,
            motis_url: &str,
            org_id: u64,
            rota_id: u64,
            availability: u64,
            weight_solver_max_seconds: i32,
            weight_solver_workers: i32,
        ) -> Result<Vec<CareListShift>, &'static str> {
            let (shifts, whitelists, holidays, rota_shifts, addresses, personals, metas, travels, coords, weights) = Self::args(
                shift_db_service,
                whitelist_db_service,
                holiday_db_service,
                rota_shift_db_service,
                org_link_db_service,
                address_db_service,
                personal_db_service,
                meta_db_service,
                weight_db_service,
                geo_db_service,
                motis_url,
                org_id,
                rota_id,
                availability,
            )
            .await?;
            Self::rota(
                rota_id,
                shifts,
                whitelists,
                holidays,
                rota_shifts,
                addresses,
                personals,
                metas,
                travels,
                coords,
                weights,
                weight_solver_max_seconds,
                weight_solver_workers,
            )
            .await
        }
    }

    mod command {
        use super::CareListHoliday;
        use super::CareListShift;
        use super::CareListSlot;
        use super::CareListWeight;
        use super::CareListWhitelist;
        use super::CareSolveRotaDto;
        use super::super::db_service::DbService;
        use super::super::geo::GeoListGeo;
        use super::super::travel::TravelComputeJourneyDto;
        use super::super::user::UserListAddress;
        use super::super::user::UserListMeta;
        use super::super::user::UserListOrgLink;
        use super::super::user::UserListPersonal;
        use super::super::super::kind::KIND_CARE_LIST_HOLIDAY;
        use super::super::super::kind::KIND_CARE_LIST_SHIFT;
        use super::super::super::kind::KIND_CARE_LIST_SLOT;
        use super::super::super::kind::KIND_CARE_LIST_WEIGHT;
        use super::super::super::kind::KIND_CARE_LIST_WHITELIST;
        use super::super::super::kind::KIND_GEO_LIST_GEO;
        use super::super::super::kind::KIND_USER_LIST_ADDRESS;
        use super::super::super::kind::KIND_USER_LIST_META;
        use super::super::super::kind::KIND_USER_LIST_ORG_LINK;
        use super::super::super::kind::KIND_USER_LIST_PERSONAL;

        impl CareSolveRotaDto {
            pub async fn rota(
                rota_id: u64,
                shifts: Vec<CareListSlot>,
                whitelists: Vec<CareListWhitelist>,
                holidays: Vec<CareListHoliday>,
                rota_shifts: Vec<CareListShift>,
                addresses: Vec<UserListAddress>,
                personals: Vec<UserListPersonal>,
                metas: Vec<UserListMeta>,
                travels: Vec<TravelComputeJourneyDto>,
                coords: Vec<GeoListGeo>,
                weights: Vec<CareListWeight>,
                weight_solver_max_seconds: i32,
                weight_solver_workers: i32,
            ) -> Result<Vec<CareListShift>, &'static str> {
                let staffs = whitelists
                    .iter()
                    .filter(|whitelist| whitelist.b_kind == CareListWhitelist::B_KIND_SHIFT)
                    .map(|whitelist| whitelist.staff_id)
                    .collect::<std::collections::BTreeSet<u64>>()
                    .into_iter()
                    .collect::<Vec<_>>();
                let service_users = shifts.iter().map(|shift| shift.user_id).collect::<std::collections::BTreeSet<u64>>().into_iter().collect::<Vec<_>>();
                let solved = Self::solver(
                    rota_id,
                    &shifts,
                    &staffs,
                    &service_users,
                    &whitelists,
                    &holidays,
                    &rota_shifts,
                    &addresses,
                    &personals,
                    &metas,
                    &travels,
                    &coords,
                    &weights,
                    weight_solver_max_seconds,
                    weight_solver_workers,
                )
                .await?;
                solved.iter().for_each(|rota_shift| {
                    tracing::info!(
                        shift = rota_shift.slot_id,
                        staff = rota_shift.staff_id,
                        start_time = rota_shift.start_time,
                        end_time = rota_shift.end_time,
                        status = rota_shift.status
                    )
                });
                Ok(solved)
            }

            pub async fn args(
                shift_db_service: &impl DbService,
                whitelist_db_service: &impl DbService,
                holiday_db_service: &impl DbService,
                rota_shift_db_service: &impl DbService,
                org_link_db_service: &impl DbService,
                address_db_service: &impl DbService,
                personal_db_service: &impl DbService,
                meta_db_service: &impl DbService,
                weight_db_service: &impl DbService,
                geo_db_service: &impl DbService,
                motis_url: &str,
                org_id: u64,
                rota_id: u64,
                availability: u64,
            ) -> Result<
                (
                    Vec<CareListSlot>,
                    Vec<CareListWhitelist>,
                    Vec<CareListHoliday>,
                    Vec<CareListShift>,
                    Vec<UserListAddress>,
                    Vec<UserListPersonal>,
                    Vec<UserListMeta>,
                    Vec<TravelComputeJourneyDto>,
                    Vec<GeoListGeo>,
                    Vec<CareListWeight>,
                ),
                &'static str,
            > {
                let same_postcode = |country: [u8; 2], postcode: [u8; 8], geo: &GeoListGeo| {
                    geo.country == country && geo.postcode.iter().filter(|byte| **byte != 0).eq(postcode.iter().filter(|byte| **byte != 0 && !byte.is_ascii_whitespace()))
                };
                let mut found_org_links = unsafe { Box::<[std::mem::MaybeUninit<UserListOrgLink>; 1000]>::new_uninit().assume_init() };
                let org_link_count = org_link_db_service
                    .filter1000(KIND_USER_LIST_ORG_LINK, |org_link: &UserListOrgLink| org_link.org_id == org_id, &mut found_org_links)
                    .await
                    ?;
                let org_links = found_org_links[..org_link_count].iter().map(|org_link| unsafe { org_link.assume_init_read() }).collect::<Vec<_>>();
                let mut found_shifts = unsafe { Box::<[std::mem::MaybeUninit<CareListSlot>; 1000]>::new_uninit().assume_init() };
                let shift_count = shift_db_service
                    .filter1000(
                        KIND_CARE_LIST_SLOT,
                        |shift: &CareListSlot| {
                            org_links.iter().any(|org_link| org_link.b_kind == UserListOrgLink::B_KIND_SHIFT && org_link.b_id == shift.id)
                                && shift.availability != CareListSlot::AVAILABILITY_NOT_AVAILABLE
                                && availability & (1 << shift.availability) != 0
                        },
                        &mut found_shifts,
                    )
                    .await
                    ?;
                let shifts = found_shifts[..shift_count].iter().map(|shift| unsafe { shift.assume_init_read() }).collect::<Vec<_>>();
                let mut found_whitelists = unsafe { Box::<[std::mem::MaybeUninit<CareListWhitelist>; 1000]>::new_uninit().assume_init() };
                let whitelist_count = whitelist_db_service
                    .filter1000(
                        KIND_CARE_LIST_WHITELIST,
                        |whitelist: &CareListWhitelist| {
                            org_links.iter().any(|org_link| org_link.b_kind == UserListOrgLink::B_KIND_WHITELIST && org_link.b_id == whitelist.id)
                                && (whitelist.b_kind == CareListWhitelist::B_KIND_SHIFT && shifts.iter().any(|shift| shift.id == whitelist.b_id)
                                    || whitelist.b_kind == CareListWhitelist::B_KIND_STAFF)
                        },
                        &mut found_whitelists,
                    )
                    .await
                    ?;
                let whitelists = found_whitelists[..whitelist_count].iter().map(|whitelist| unsafe { whitelist.assume_init_read() }).collect::<Vec<_>>();
                let mut found_holidays = unsafe { Box::<[std::mem::MaybeUninit<CareListHoliday>; 1000]>::new_uninit().assume_init() };
                let holiday_count = holiday_db_service.limit1000(KIND_CARE_LIST_HOLIDAY, &mut found_holidays).await?;
                let holidays: Vec<CareListHoliday> = found_holidays[..holiday_count]
                    .iter()
                    .map(|holiday| unsafe { holiday.assume_init_read() })
                    .filter(|holiday| {
                        whitelists.iter().any(|whitelist| whitelist.staff_id == holiday.staff_id)
                            && availability & (1 << holiday.availability) != 0
                    })
                    .collect();
                let mut found_rota_shifts = unsafe { Box::<[std::mem::MaybeUninit<CareListShift>; 1000]>::new_uninit().assume_init() };
                let rota_shift_count = rota_shift_db_service
                    .filter1000(
                        KIND_CARE_LIST_SHIFT,
                        |rota_shift: &CareListShift| rota_shift.rota_id == rota_id && shifts.iter().any(|shift| shift.id == rota_shift.slot_id),
                        &mut found_rota_shifts,
                    )
                    .await
                    ?;
                let rota_shifts = found_rota_shifts[..rota_shift_count].iter().map(|rota_shift| unsafe { rota_shift.assume_init_read() }).collect::<Vec<_>>();
                let users = whitelists
                    .iter()
                    .filter(|whitelist| whitelist.b_kind == CareListWhitelist::B_KIND_SHIFT)
                    .map(|whitelist| whitelist.staff_id)
                    .chain(shifts.iter().map(|shift| shift.user_id))
                    .collect::<std::collections::BTreeSet<u64>>();
                let mut found_addresses = unsafe { Box::<[std::mem::MaybeUninit<UserListAddress>; 1000]>::new_uninit().assume_init() };
                let address_count = address_db_service
                    .filter1000(KIND_USER_LIST_ADDRESS, |address: &UserListAddress| users.contains(&address.user_id), &mut found_addresses)
                    .await
                    ?;
                let addresses = found_addresses[..address_count].iter().map(|address| unsafe { address.assume_init_read() }).collect::<Vec<_>>();
                let mut found_personals = unsafe { Box::<[std::mem::MaybeUninit<UserListPersonal>; 1000]>::new_uninit().assume_init() };
                let personal_count = personal_db_service
                    .filter1000(KIND_USER_LIST_PERSONAL, |personal: &UserListPersonal| users.contains(&personal.user_id), &mut found_personals)
                    .await
                    ?;
                let personals = found_personals[..personal_count].iter().map(|personal| unsafe { personal.assume_init_read() }).collect::<Vec<_>>();
                let mut found_metas = unsafe { Box::<[std::mem::MaybeUninit<UserListMeta>; 1000]>::new_uninit().assume_init() };
                let meta_count = meta_db_service
                    .filter1000(KIND_USER_LIST_META, |meta: &UserListMeta| users.contains(&meta.user_id), &mut found_metas)
                    .await
                    ?;
                let metas = found_metas[..meta_count].iter().map(|meta| unsafe { meta.assume_init_read() }).collect::<Vec<_>>();
                let place = |user_id: u64| {
                    addresses
                        .iter()
                        .find(|address| address.user_id == user_id && address.postcode[0] != 0)
                        .map(|address| (address.country, address.postcode))
                };
                let postcodes: std::collections::BTreeSet<(([u8; 2], [u8; 8]), ([u8; 2], [u8; 8]))> = whitelists
                    .iter()
                    .filter(|whitelist| whitelist.b_kind == CareListWhitelist::B_KIND_SHIFT)
                    .filter_map(|whitelist| {
                        let from = place(whitelist.staff_id)?;
                        let to = place(shifts.iter().find(|shift| shift.id == whitelist.b_id)?.user_id)?;
                        (from != to).then_some((from, to))
                    })
                    .chain(
                        whitelists
                            .iter()
                            .filter(|whitelist_a| whitelist_a.b_kind == CareListWhitelist::B_KIND_SHIFT)
                            .flat_map(|whitelist_a| {
                                whitelists
                                    .iter()
                                    .filter(move |whitelist_b| whitelist_b.b_kind == CareListWhitelist::B_KIND_SHIFT && whitelist_b.staff_id == whitelist_a.staff_id)
                                    .map(move |whitelist_b| (whitelist_a, whitelist_b))
                            })
                            .filter_map(|(whitelist_a, whitelist_b)| {
                                let shift_a = shifts.iter().find(|shift| shift.id == whitelist_a.b_id)?;
                                let shift_b = shifts.iter().find(|shift| shift.id == whitelist_b.b_id)?;
                                let from = place(shift_a.user_id)?;
                                let to = place(shift_b.user_id)?;
                                (from != to
                                    && shift_a.earliest_start != u16::MAX
                                    && shift_a.duration_mins != u16::MAX
                                    && shift_b.latest_start != u16::MAX
                                    && i64::from(shift_a.earliest_start) + i64::from(shift_a.duration_mins) <= i64::from(shift_b.latest_start))
                                .then_some((from, to))
                            }),
                    )
                    .collect();
                let mut found_weights = unsafe { Box::<[std::mem::MaybeUninit<CareListWeight>; 1000]>::new_uninit().assume_init() };
                let weight_count = weight_db_service.limit1000(KIND_CARE_LIST_WEIGHT, &mut found_weights).await?;
                let weights = found_weights[..weight_count].iter().map(|weight| unsafe { weight.assume_init_read() }).collect::<Vec<_>>();
                let mut found_geos = unsafe { Box::<[std::mem::MaybeUninit<GeoListGeo>; 1000]>::new_uninit().assume_init() };
                let geo_count = geo_db_service
                    .filter1000(
                        KIND_GEO_LIST_GEO,
                        |geo: &GeoListGeo| addresses.iter().any(|address| same_postcode(address.country, address.postcode, geo)),
                        &mut found_geos,
                    )
                    .await
                    ?;
                let coords = found_geos[..geo_count].iter().map(|geo| unsafe { geo.assume_init_read() }).collect::<Vec<_>>();
                if let Some(address) = addresses
                    .iter()
                    .find(|address| address.postcode[0] != 0 && !coords.iter().any(|geo| same_postcode(address.country, address.postcode, geo)))
                {
                    tracing::Span::current().record("message", tracing::field::display(format_args!("no postcode {} in {}", String::from_utf8_lossy(&address.postcode).trim_end_matches('\0'), String::from_utf8_lossy(&address.country))));
                    return Err("an address has a postcode geo does not have");
                }
                let travels = {
                    let coords = &coords;
                    futures::future::try_join_all(postcodes.iter().map(|(from, to)| async move {
                        let from = coords
                            .iter()
                            .find(|geo| same_postcode(from.0, from.1, geo))
                            .ok_or_else(|| {
                                tracing::Span::current().record("message", tracing::field::display(format_args!("no coords for postcode {}", String::from_utf8_lossy(&from.1))));
                                "a postcode has no coords"
                            })?;
                        let to = coords
                            .iter()
                            .find(|geo| same_postcode(to.0, to.1, geo))
                            .ok_or_else(|| {
                                tracing::Span::current().record("message", tracing::field::display(format_args!("no coords for postcode {}", String::from_utf8_lossy(&to.1))));
                                "a postcode has no coords"
                            })?;
                        let mut travel_compute_journey_dto: TravelComputeJourneyDto = unsafe { std::mem::zeroed() };
                        travel_compute_journey_dto.from_lat = from.lat;
                        travel_compute_journey_dto.from_long = from.long;
                        travel_compute_journey_dto.to_lat = to.lat;
                        travel_compute_journey_dto.to_long = to.long;
                        TravelComputeJourneyDto::handle_compute_journey(motis_url, travel_compute_journey_dto).await
                    }))
                    .await?
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
                };
                tracing::info!(
                    org_links = org_links.len(),
                    shifts = shifts.len(),
                    whitelists = whitelists.len(),
                    holidays = holidays.len(),
                    rota_shifts = rota_shifts.len(),
                    users = users.len(),
                    addresses = addresses.len(),
                    personals = personals.len(),
                    metas = metas.len(),
                    weights = weights.len(),
                    postcodes = postcodes.len(),
                    coords = coords.len(),
                    travels = travels.len()
                );
                Ok((shifts, whitelists, holidays, rota_shifts, addresses, personals, metas, travels, coords, weights))
            }

            async fn solver(
                rota_id: u64,
                shifts: &[CareListSlot],
                staffs: &[u64],
                service_users: &[u64],
                whitelists: &[CareListWhitelist],
                holidays: &[CareListHoliday],
                rota_shifts: &[CareListShift],
                addresses: &[UserListAddress],
                personals: &[UserListPersonal],
                metas: &[UserListMeta],
                travels: &[TravelComputeJourneyDto],
                coords: &[GeoListGeo],
                weights: &[CareListWeight],
                weight_solver_max_seconds: i32,
                weight_solver_workers: i32,
            ) -> Result<Vec<CareListShift>, &'static str> {
                let weight = weights.first().ok_or("weights has no row")?;
                let time = |value: u16| (value != u16::MAX).then(|| i64::from(value));
                let rule = |value: u8| (value != u8::MAX).then(|| i64::from(value));
                let staff_position = |id: u64| staffs.iter().position(|staff| *staff == id).map(|position| position as i64 + 1);
                let shift_position = |id: u64| shifts.iter().position(|shift| shift.id == id).map(|position| position as i64 + 1);
                let point = |lat: f64, long: f64| {
                    coords
                        .iter()
                        .position(|geo| geo.lat == lat && geo.long == long)
                        .map(|position| position as i64 + 1)
                };
                let home = |user_id: u64| {
                    addresses
                        .iter()
                        .find(|address| address.user_id == user_id && address.postcode[0] != 0)
                        .and_then(|address| {
                            coords.iter().find(|geo| {
                                geo.country == address.country && geo.postcode.iter().filter(|byte| **byte != 0).eq(address.postcode.iter().filter(|byte| **byte != 0 && !byte.is_ascii_whitespace()))
                            })
                        })
                        .and_then(|geo| point(geo.lat, geo.long))
                        .map(Some)
                        .ok_or_else(|| {
                            tracing::Span::current().record("message", tracing::field::display(format_args!("user {user_id} has no postcode in coords")));
                            "a user has no postcode in coords"
                        })
                };
                let pinned = |shift: &CareListSlot, nth: usize| {
                    rota_shifts
                        .iter()
                        .filter(|rota_shift| rota_shift.slot_id == shift.id && rota_shift.status == CareListShift::STATUS_TRUE)
                        .nth(nth)
                        .map(|rota_shift| {
                            staff_position(rota_shift.staff_id).ok_or_else(|| {
                                tracing::Span::current().record("message", tracing::field::display(format_args!("shift {} pins staff {} who is not whitelisted", shift.id, rota_shift.staff_id)));
                                "a shift pins a staff who is not whitelisted"
                            })
                        })
                        .transpose()
                };
                let whitelisted = whitelists
                    .iter()
                    .filter(|whitelist| whitelist.b_kind == CareListWhitelist::B_KIND_SHIFT)
                    .filter_map(|whitelist| Some((staff_position(whitelist.staff_id)?, shift_position(whitelist.b_id)?, i64::from(whitelist.b_kind) + 1)))
                    .chain(
                        whitelists
                            .iter()
                            .filter(|whitelist| whitelist.b_kind == CareListWhitelist::B_KIND_STAFF)
                            .filter_map(|whitelist| Some((staff_position(whitelist.staff_id)?, staff_position(whitelist.b_id)?, i64::from(whitelist.b_kind) + 1))),
                    )
                    .collect::<Vec<_>>();
                let away = holidays
                    .iter()
                    .filter_map(|holiday| Some((staff_position(holiday.staff_id)?, i64::from(holiday.availability) + 1, i64::from(holiday.is_on != 0))))
                    .collect::<Vec<_>>();
                let routes = travels
                    .iter()
                    .map(|travel| {
                        Ok((
                            point(travel.from_lat, travel.from_long).ok_or("a travel starts at no postcode in coords")?,
                            point(travel.to_lat, travel.to_long).ok_or("a travel ends at no postcode in coords")?,
                        ))
                    })
                    .collect::<Result<Vec<_>, &str>>()?;
                let lists = std::collections::BTreeMap::from([
                    (
                        "shifts_service_user_id",
                        shifts
                            .iter()
                            .map(|shift| {
                                service_users
                                    .iter()
                                    .position(|service_user| *service_user == shift.user_id)
                                    .map(|position| Some(position as i64 + 1))
                                    .ok_or_else(|| {
                                        tracing::Span::current().record("message", tracing::field::display(format_args!("shift {} has no service user", shift.id)));
                                        "a shift has no service user"
                                    })
                            })
                            .collect::<Result<Vec<_>, &str>>()?,
                    ),
                    ("shifts_availability", shifts.iter().map(|shift| Some(i64::from(shift.availability) + 1)).collect()),
                    (
                        "shifts_earliest_start",
                        shifts
                            .iter()
                            .map(|shift| {
                                time(shift.earliest_start).map(Some).ok_or_else(|| {
                                    tracing::Span::current().record("message", tracing::field::display(format_args!("shift {} has no earliest_start", shift.id)));
                                    "a shift has no earliest_start"
                                })
                            })
                            .collect::<Result<Vec<_>, &str>>()?,
                    ),
                    (
                        "shifts_latest_start",
                        shifts
                            .iter()
                            .map(|shift| {
                                time(shift.latest_start).map(Some).ok_or_else(|| {
                                    tracing::Span::current().record("message", tracing::field::display(format_args!("shift {} has no latest_start", shift.id)));
                                    "a shift has no latest_start"
                                })
                            })
                            .collect::<Result<Vec<_>, &str>>()?,
                    ),
                    ("shifts_ideal_start", shifts.iter().map(|shift| time(shift.ideal_start)).collect()),
                    ("shifts_permissioned_from", shifts.iter().map(|shift| time(shift.permissioned_from)).collect()),
                    ("shifts_permissioned_to", shifts.iter().map(|shift| time(shift.permissioned_to)).collect()),
                    (
                        "shifts_duration_mins",
                        shifts
                            .iter()
                            .map(|shift| {
                                time(shift.duration_mins).map(Some).ok_or_else(|| {
                                    tracing::Span::current().record("message", tracing::field::display(format_args!("shift {} has no duration_mins", shift.id)));
                                    "a shift has no duration_mins"
                                })
                            })
                            .collect::<Result<Vec<_>, &str>>()?,
                    ),
                    (
                        "shifts_max_late_mins",
                        shifts
                            .iter()
                            .map(|shift| {
                                rule(shift.max_late_mins).map(Some).ok_or_else(|| {
                                    tracing::Span::current().record("message", tracing::field::display(format_args!("shift {} has no max_late_mins", shift.id)));
                                    "a shift has no max_late_mins"
                                })
                            })
                            .collect::<Result<Vec<_>, &str>>()?,
                    ),
                    ("shifts_start_time", shifts.iter().map(|shift| time(shift.start_time)).collect()),
                    (
                        "shifts_weight",
                        shifts
                            .iter()
                            .map(|shift| {
                                rule(shift.weight).map(Some).ok_or_else(|| {
                                    tracing::Span::current().record("message", tracing::field::display(format_args!("shift {} has no weight", shift.id)));
                                    "a shift has no weight"
                                })
                            })
                            .collect::<Result<Vec<_>, &str>>()?,
                    ),
                    (
                        "shifts_max_early_leave_min",
                        shifts
                            .iter()
                            .map(|shift| {
                                rule(shift.max_early_leave_min).map(Some).ok_or_else(|| {
                                    tracing::Span::current().record("message", tracing::field::display(format_args!("shift {} has no max_early_leave_min", shift.id)));
                                    "a shift has no max_early_leave_min"
                                })
                            })
                            .collect::<Result<Vec<_>, &str>>()?,
                    ),
                    (
                        "shifts_staffs_early_leave_count",
                        shifts
                            .iter()
                            .map(|shift| {
                                rule(shift.staffs_early_leave_count).map(Some).ok_or_else(|| {
                                    tracing::Span::current().record("message", tracing::field::display(format_args!("shift {} has no staffs_early_leave_count", shift.id)));
                                    "a shift has no staffs_early_leave_count"
                                })
                            })
                            .collect::<Result<Vec<_>, &str>>()?,
                    ),
                    ("shifts_gender", shifts.iter().map(|shift| rule(shift.gender).map(|gender| gender + 1)).collect()),
                    ("shifts_staff1_id", shifts.iter().map(|shift| pinned(shift, 0)).collect::<Result<Vec<_>, &str>>()?),
                    ("shifts_staff2_id", shifts.iter().map(|shift| pinned(shift, 1)).collect::<Result<Vec<_>, &str>>()?),
                    (
                        "shifts_staffs_required",
                        shifts
                            .iter()
                            .map(|shift| {
                                rule(shift.staffs_required).map(Some).ok_or_else(|| {
                                    tracing::Span::current().record("message", tracing::field::display(format_args!("shift {} has no staffs_required", shift.id)));
                                    "a shift has no staffs_required"
                                })
                            })
                            .collect::<Result<Vec<_>, &str>>()?,
                    ),
                    ("staffs_postcode", staffs.iter().map(|staff| home(*staff)).collect::<Result<Vec<_>, &str>>()?),
                    (
                        "staffs_gender",
                        staffs
                            .iter()
                            .map(|staff| personals.iter().find(|personal| personal.user_id == *staff).and_then(|personal| rule(personal.gender)).map(|gender| gender + 1))
                            .collect(),
                    ),
                    (
                        "staffs_transport",
                        staffs
                            .iter()
                            .map(|staff| {
                                metas
                                    .iter()
                                    .find(|meta| meta.user_id == *staff)
                                    .and_then(|meta| rule(meta.transport))
                                    .map(|transport| Some(transport + 1))
                                    .ok_or_else(|| {
                                        tracing::Span::current().record("message", tracing::field::display(format_args!("staff {staff} has no transport")));
                                        "a staff has no transport"
                                    })
                            })
                            .collect::<Result<Vec<_>, &str>>()?,
                    ),
                    ("staffs_break_mins", staffs.iter().map(|staff| metas.iter().find(|meta| meta.user_id == *staff).and_then(|meta| time(meta.break_mins))).collect()),
                    (
                        "staffs_break_required_after_mins",
                        staffs
                            .iter()
                            .map(|staff| metas.iter().find(|meta| meta.user_id == *staff).and_then(|meta| time(meta.break_required_after_mins)))
                            .collect(),
                    ),
                    (
                        "staffs_availability",
                        staffs
                            .iter()
                            .map(|staff| {
                                metas
                                    .iter()
                                    .find(|meta| meta.user_id == *staff)
                                    .map(|meta| Some(meta.availability as i64))
                                    .ok_or_else(|| {
                                        tracing::Span::current().record("message", tracing::field::display(format_args!("staff {staff} has no availability")));
                                        "a staff has no availability"
                                    })
                            })
                            .collect::<Result<Vec<_>, &str>>()?,
                    ),
                    ("service_users_postcode", service_users.iter().map(|service_user| home(*service_user)).collect::<Result<Vec<_>, &str>>()?),
                    (
                        "service_users_distinct_staff_per_day",
                        service_users
                            .iter()
                            .map(|service_user| metas.iter().find(|meta| meta.user_id == *service_user).and_then(|meta| rule(meta.distinct_staff_per_day)))
                            .collect(),
                    ),
                    (
                        "service_users_staff_call_per_day",
                        service_users
                            .iter()
                            .map(|service_user| metas.iter().find(|meta| meta.user_id == *service_user).and_then(|meta| rule(meta.staff_call_per_day)))
                            .collect(),
                    ),
                    ("whitelists_staff_id", whitelisted.iter().map(|(staff, _, _)| Some(*staff)).collect()),
                    ("whitelists_b_id", whitelisted.iter().map(|(_, b, _)| Some(*b)).collect()),
                    ("whitelists_b_kind", whitelisted.iter().map(|(_, _, b_kind)| Some(*b_kind)).collect()),
                    ("holidays_staff_id", away.iter().map(|(staff, _, _)| Some(*staff)).collect()),
                    ("holidays_availability", away.iter().map(|(_, availability, _)| Some(*availability)).collect()),
                    ("holidays_is_on", away.iter().map(|(_, _, is_on)| Some(*is_on)).collect()),
                    ("travels_from", routes.iter().map(|(from, _)| Some(*from)).collect()),
                    ("travels_to", routes.iter().map(|(_, to)| Some(*to)).collect()),
                    ("travels_transport", travels.iter().map(|travel| Some(i64::from(travel.transport) + 1)).collect()),
                    ("travels_travel_mins", travels.iter().map(|travel| Some(i64::from(travel.travel_mins))).collect()),
                    ("travels_departure_time", travels.iter().map(|travel| travel.departure_time().map(|time| time.rem_euclid(24 * 60 * 60) / 60)).collect()),
                ]);
                let scalars = std::collections::BTreeMap::from([
                    ("weight_min_same_client_gap_mins", weight.weight_min_same_client_gap_mins),
                    ("weight_penalty_partial_double_up", weight.weight_penalty_partial_double_up),
                    ("weight_penalty_per_minute_early_leave", weight.weight_penalty_per_minute_early_leave),
                    ("weight_penalty_per_minute_late", weight.weight_penalty_per_minute_late),
                    ("weight_penalty_per_minute_permissioned_stretch", weight.weight_penalty_per_minute_permissioned_stretch),
                    ("weight_penalty_per_minute_start_moved", weight.weight_penalty_per_minute_start_moved),
                    ("weight_penalty_per_minute_travel", weight.weight_penalty_per_minute_travel),
                    ("weight_penalty_per_taxi_journey", weight.weight_penalty_per_taxi_journey),
                    ("weight_penalty_uncovered_visit", weight.weight_penalty_uncovered_visit),
                ]);
                let model = std::env::temp_dir().join("solve.mzn");
                std::fs::write(&model, include_str!("solve.mzn")).map_err(|error| {
                    tracing::Span::current().record("message", tracing::field::display(&error));
                    "solve.mzn could not be written"
                })?;
                let data = std::env::temp_dir().join("solve.dzn");
                std::fs::write(
                    &data,
                    lists
                        .iter()
                        .map(|(name, values)| format!("{name} = [{}];\n", values.iter().map(|value| value.as_ref().map_or("<>".to_string(), i64::to_string)).collect::<Vec<_>>().join(", ")))
                        .chain(scalars.iter().map(|(name, value)| format!("{name} = {value};\n")))
                        .collect::<String>(),
                )
                .map_err(|error| {
                    tracing::Span::current().record("message", tracing::field::display(&error));
                    "solve.dzn could not be written"
                })?;
                let solved = tokio::process::Command::new("minizinc")
                    .args(["--solver", "cp-sat"])
                    .arg("--time-limit")
                    .arg((i64::from(weight_solver_max_seconds) * 1000).to_string())
                    .arg("--parallel")
                    .arg(weight_solver_workers.to_string())
                    .arg(&model)
                    .arg(&data)
                    .output()
                    .await
                    .map_err(|error| {
                        tracing::Span::current().record("message", tracing::field::display(&error));
                        "minizinc could not be run"
                    })?;
                if !solved.status.success() {
                    tracing::Span::current().record("message", tracing::field::display(format_args!("minizinc exited {}: {}", solved.status, String::from_utf8_lossy(&solved.stderr))));
                    return Err("minizinc failed");
                }
                let stdout = String::from_utf8(solved.stdout).map_err(|error| {
                    tracing::Span::current().record("message", tracing::field::display(&error));
                    "minizinc wrote output that is not utf8"
                })?;
                let numbers = stdout
                    .rsplit("----------")
                    .nth(1)
                    .ok_or_else(|| {
                        tracing::Span::current().record("message", tracing::field::display(format_args!("minizinc found no rota: {stdout}")));
                        "minizinc found no rota"
                    })?
                    .split_whitespace()
                    .map(str::parse::<i64>)
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(|error| {
                        tracing::Span::current().record("message", tracing::field::display(&error));
                        "minizinc wrote a rota that is not numbers"
                    })?;
                let penalty = numbers.first().ok_or_else(|| {
                    tracing::Span::current().record("message", tracing::field::display(format_args!("minizinc found no rota: {stdout}")));
                    "minizinc found no rota"
                })?;
                tracing::info!(penalty);
                let placements = numbers[1..]
                    .chunks_exact(3)
                    .map(|placement| Ok((usize::try_from(placement[0])?, usize::try_from(placement[1])?, u32::try_from(placement[2])?)))
                    .collect::<Result<Vec<(usize, usize, u32)>, std::num::TryFromIntError>>()
                    .map_err(|error| {
                        tracing::Span::current().record("message", tracing::field::display(&error));
                        "minizinc placed a number out of range"
                    })?;
                placements
                    .iter()
                    .map(|(placed, staff, minute)| {
                        let shift = shifts.get(placed - 1).ok_or_else(|| {
                            tracing::Span::current().record("message", tracing::field::display(format_args!("minizinc placed shift {placed} which is not in the list")));
                            "minizinc placed a shift which is not in the list"
                        })?;
                        let staff = staffs.get(staff - 1).ok_or_else(|| {
                            tracing::Span::current().record("message", tracing::field::display(format_args!("minizinc placed staff {staff} who is not in the list")));
                            "minizinc placed a staff who is not in the list"
                        })?;
                        let duration_mins = time(shift.duration_mins).ok_or_else(|| {
                            tracing::Span::current().record("message", tracing::field::display(format_args!("shift {} has no duration_mins", shift.id)));
                            "a shift has no duration_mins"
                        })?;
                        Ok(match rota_shifts
                            .iter()
                            .find(|rota_shift| rota_shift.slot_id == shift.id && rota_shift.staff_id == *staff && rota_shift.status == CareListShift::STATUS_TRUE)
                        {
                            Some(pinned_rota_shift) => *pinned_rota_shift,
                            None => {
                                let mut rota_shift: CareListShift = unsafe { std::mem::zeroed() };
                                rota_shift.kind = u16::from(KIND_CARE_LIST_SHIFT);
                                rota_shift.rota_id = rota_id;
                                rota_shift.staff_id = *staff;
                                rota_shift.slot_id = shift.id;
                                rota_shift.start_time = minute * 60;
                                rota_shift.end_time = (minute
                                    + u32::try_from(duration_mins).map_err(|error| {
                                        tracing::Span::current().record("message", tracing::field::display(&error));
                                        "a shift's duration_mins is out of range"
                                    })?)
                                    * 60
                                    % (24 * 60 * 60);
                                rota_shift.status = CareListShift::STATUS_FALSE;
                                rota_shift
                            }
                        })
                    })
                    .collect()
            }
        }
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CareListNearbyShiftDto {
        pub id: u64,
        pub min: u32,
        pub max: u32,
        pub postcode: [u8; 10],
        _pad: [u8; 38],
    }

    impl CareListNearbyShiftDto {
        #[tracing::instrument(
            skip_all,
            fields(
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_list_nearby_shift(
            State(state): State<AppState>,
            body: Bytes,
        ) -> Result<String, (StatusCode, &'static str)> {
            let span = tracing::Span::current();
            if body.len() != 64 {
                span.record("status", 400).record("message", tracing::field::display(format_args!("PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride, got {}", body.len())));
                return Err((StatusCode::BAD_REQUEST, "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride"));
            }
            let care_list_nearby_shift_dto: CareListNearbyShiftDto = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const CareListNearbyShiftDto) };
            let postcode = String::from_utf8_lossy(&care_list_nearby_shift_dto.postcode).trim_end_matches('\0').to_string();
            let travel_url = std::env::var("TRAVEL_URL").map_err(|error| {
                span.record("status", 500).record("message", tracing::field::display(&error));
                (StatusCode::INTERNAL_SERVER_ERROR, "TRAVEL_URL is not set")
            })?;
            Self::handle_list_nearby_shift(
                state.database.as_ref(),
                &travel_url,
                &postcode,
                care_list_nearby_shift_dto.min as i32,
                care_list_nearby_shift_dto.max as i32,
            )
            .await
            .map_err(|error| {
                span.record("status", 500).record("message", error);
                (StatusCode::INTERNAL_SERVER_ERROR, error)
            })
        }

        pub async fn handle_list_nearby_shift(
            db_service: &impl super::db_service::DbService,
            travel_url: &str,
            postcode: &str,
            min: i32,
            max: i32,
        ) -> Result<String, &'static str> {
            Ok("".to_string())
        }
    }
}

pub mod chat {
    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ChatListPost {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub user_id: u64,     // Offset 16..24 (8 bytes)
        pub body_id: u64,     // Offset 24..32 (8 bytes)
        _pad: [u8; 32],       // Offset 32..64 (32 bytes)
    }

    impl ChatListPost {
        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_USER_ID: u32 = 1;
        pub const FIELD_BODY_ID: u32 = 2;

        pub fn passes<T: PartialOrd>(ops: u64, field: u32, actual: T, wanted: T) -> bool {
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_GT => actual > wanted,
                Self::OP_GTE => actual >= wanted,
                Self::OP_LT => actual < wanted,
                Self::OP_LTE => actual <= wanted,
                _ => false,
            }
        }

        pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
            Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
                && Self::passes(ops, Self::FIELD_USER_ID, self.user_id, wanted.user_id)
                && Self::passes(ops, Self::FIELD_BODY_ID, self.body_id, wanted.body_id)
        }

        pub fn list_post(&mut self) {}

        pub fn post_list_post(&mut self) {}

        pub fn put_list_post(&mut self) {}

        pub fn patch_list_post_user_id(&mut self) {}

        pub fn patch_list_post_body_id(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ChatListBody {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub text: [u8; 40],   // Offset 16..56 (40 bytes)
        _pad: [u8; 8],        // Offset 56..64 (8 bytes)
    }

    impl ChatListBody {
        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;
        pub const OP_STARTS_WITH: u8 = 6;
        pub const OP_CONTAINS: u8 = 7;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_TEXT: u32 = 1;

        pub fn passes<T: PartialOrd>(ops: u64, field: u32, actual: T, wanted: T) -> bool {
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_GT => actual > wanted,
                Self::OP_GTE => actual >= wanted,
                Self::OP_LT => actual < wanted,
                Self::OP_LTE => actual <= wanted,
                _ => false,
            }
        }

        pub fn passes_text<const N: usize>(
            ops: u64,
            field: u32,
            actual: &[u8; N],
            wanted: &[u8; N],
        ) -> bool {
            let actual_len = match actual.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            let wanted_len = match wanted.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_STARTS_WITH => actual[..actual_len].starts_with(&wanted[..wanted_len]),
                Self::OP_CONTAINS => {
                    wanted_len == 0
                        || actual[..actual_len]
                            .windows(wanted_len)
                            .any(|window| window == &wanted[..wanted_len])
                }
                _ => false,
            }
        }

        pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
            Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
                && Self::passes_text(ops, Self::FIELD_TEXT, &self.text, &wanted.text)
        }

        pub fn list_body(&mut self) {}

        pub fn post_list_body(&mut self) {}

        pub fn put_list_body(&mut self) {}

        pub fn patch_list_body_text(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ChatListReply {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub post_id: u64,     // Offset 16..24 (8 bytes)
        pub user_id: u64,     // Offset 24..32 (8 bytes)
        pub body_id: u64,     // Offset 32..40 (8 bytes)
        _pad: [u8; 24],       // Offset 40..64 (24 bytes)
    }

    impl ChatListReply {
        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_POST_ID: u32 = 1;
        pub const FIELD_USER_ID: u32 = 2;
        pub const FIELD_BODY_ID: u32 = 3;

        pub fn passes<T: PartialOrd>(ops: u64, field: u32, actual: T, wanted: T) -> bool {
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_GT => actual > wanted,
                Self::OP_GTE => actual >= wanted,
                Self::OP_LT => actual < wanted,
                Self::OP_LTE => actual <= wanted,
                _ => false,
            }
        }

        pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
            Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
                && Self::passes(ops, Self::FIELD_POST_ID, self.post_id, wanted.post_id)
                && Self::passes(ops, Self::FIELD_USER_ID, self.user_id, wanted.user_id)
                && Self::passes(ops, Self::FIELD_BODY_ID, self.body_id, wanted.body_id)
        }

        pub fn list_reply(&mut self) {}

        pub fn post_list_reply(&mut self) {}

        pub fn put_list_reply(&mut self) {}

        pub fn patch_list_reply_post_id(&mut self) {}

        pub fn patch_list_reply_user_id(&mut self) {}

        pub fn patch_list_reply_body_id(&mut self) {}
    }
}

pub mod geo {
    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct GeoListGeo {
        pub id: u64,            // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,          // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],   // Offset 10..16 (6 bytes - Header Total: 16B)
        pub lat: f64,           // Offset 16..24 (8 bytes)
        pub long: f64,          // Offset 24..32 (8 bytes)
        pub country: [u8; 2],   // Offset 32..34 (2 bytes)
        pub postcode: [u8; 10], // Offset 34..44 (10 bytes)
        _pad: [u8; 20],         // Offset 44..64 (20 bytes)
    }

    impl GeoListGeo {
        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;
        pub const OP_STARTS_WITH: u8 = 6;
        pub const OP_CONTAINS: u8 = 7;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_LAT: u32 = 1;
        pub const FIELD_LONG: u32 = 2;
        pub const FIELD_COUNTRY: u32 = 3;
        pub const FIELD_POSTCODE: u32 = 4;

        pub fn passes<T: PartialOrd>(ops: u64, field: u32, actual: T, wanted: T) -> bool {
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_GT => actual > wanted,
                Self::OP_GTE => actual >= wanted,
                Self::OP_LT => actual < wanted,
                Self::OP_LTE => actual <= wanted,
                _ => false,
            }
        }

        pub fn passes_text<const N: usize>(
            ops: u64,
            field: u32,
            actual: &[u8; N],
            wanted: &[u8; N],
        ) -> bool {
            let actual_len = match actual.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            let wanted_len = match wanted.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_STARTS_WITH => actual[..actual_len].starts_with(&wanted[..wanted_len]),
                Self::OP_CONTAINS => {
                    wanted_len == 0
                        || actual[..actual_len]
                            .windows(wanted_len)
                            .any(|window| window == &wanted[..wanted_len])
                }
                _ => false,
            }
        }

        pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
            Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
                && Self::passes(ops, Self::FIELD_LAT, self.lat, wanted.lat)
                && Self::passes(ops, Self::FIELD_LONG, self.long, wanted.long)
                && Self::passes_text(ops, Self::FIELD_COUNTRY, &self.country, &wanted.country)
                && Self::passes_text(ops, Self::FIELD_POSTCODE, &self.postcode, &wanted.postcode)
        }

        pub fn list_geo(&mut self) {}

        pub fn post_list_geo(&mut self) {}

        pub fn put_list_geo(&mut self) {}

        pub fn patch_list_geo_lat(&mut self) {}

        pub fn patch_list_geo_long(&mut self) {}

        pub fn patch_list_geo_country(&mut self) {}

        pub fn patch_list_geo_postcode(&mut self) {}
    }
}

pub mod music {
    use super::commands::serve::AppState;
    use super::db_service::DbService;
    use super::id_service::IdService;
    use super::super::kind::KIND_MUSIC_LIST_ASSET;
    use axum::extract::{Multipart, State};
    use axum::http::StatusCode;
    use axum_extra::TypedHeader;
    use axum_extra::headers::Authorization;
    use axum_extra::headers::authorization::Bearer;
    use tokio::io::AsyncRead;



    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct MusicListAsset {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub user_id: u64,     // Offset 16..24 (8 bytes)
        pub asset_type: u8,   // Offset 24..25 (1 byte)
        pub name: [u8; 16],   // Offset 25..64 (39 bytes)
    }

    impl MusicListAsset {
        pub const ASSET_TYPE_AUDIO: u8 = 0;
        pub const ASSET_TYPE_IMAGE: u8 = 1;
        pub const ASSET_TYPE_VIDEO: u8 = 2;
        pub const ASSET_TYPE_PROTAGONIST: u8 = 3;

        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;
        pub const OP_STARTS_WITH: u8 = 6;
        pub const OP_CONTAINS: u8 = 7;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_USER_ID: u32 = 1;
        pub const FIELD_ASSET_TYPE: u32 = 2;
        pub const FIELD_NAME: u32 = 3;

        pub fn passes<T: PartialOrd>(ops: u64, field: u32, actual: T, wanted: T) -> bool {
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_GT => actual > wanted,
                Self::OP_GTE => actual >= wanted,
                Self::OP_LT => actual < wanted,
                Self::OP_LTE => actual <= wanted,
                _ => false,
            }
        }

        pub fn passes_text<const N: usize>(
            ops: u64,
            field: u32,
            actual: &[u8; N],
            wanted: &[u8; N],
        ) -> bool {
            let actual_len = match actual.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            let wanted_len = match wanted.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_STARTS_WITH => actual[..actual_len].starts_with(&wanted[..wanted_len]),
                Self::OP_CONTAINS => {
                    wanted_len == 0
                        || actual[..actual_len]
                            .windows(wanted_len)
                            .any(|window| window == &wanted[..wanted_len])
                }
                _ => false,
            }
        }

        pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
            Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
                && Self::passes(ops, Self::FIELD_USER_ID, self.user_id, wanted.user_id)
                && Self::passes(
                    ops,
                    Self::FIELD_ASSET_TYPE,
                    self.asset_type,
                    wanted.asset_type,
                )
                && Self::passes_text(ops, Self::FIELD_NAME, &self.name, &wanted.name)
        }

        pub fn list_asset(&mut self) {}

        pub fn post_list_asset(&mut self) {}

        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                file = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_post_list_asset(
            State(state): State<AppState>,
            TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
            mut multipart: Multipart,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            use futures::TryStreamExt;
            use tokio::io::AsyncReadExt;
            let span = tracing::Span::current();
            let user_list_id = super::user::middleware::require(state.database.as_ref(), bearer.token(), &span, super::user::UserListId::MASK_USER_TYPE_MANAGEMENT, "only management may create assets").await?;
            while let Ok(Some(field)) = multipart.next_field().await {
                if field.name() == Some("file") {
                    let file_name = field.file_name().ok_or_else(|| {
                        span.record("status", 400).record("message", "the 'file' part has no filename");
                        (StatusCode::BAD_REQUEST, "the 'file' part has no filename")
                    })?;
                    span.record("file", tracing::field::display(file_name));
                    let mut name = [0u8; 16];
                    name.get_mut(..file_name.len())
                        .ok_or_else(|| {
                            span.record("status", 400).record("message", "the filename is longer than 16 bytes");
                            (StatusCode::BAD_REQUEST, "the filename is longer than 16 bytes")
                        })?
                        .copy_from_slice(file_name.as_bytes());
                    let mut reader = tokio_util::io::StreamReader::new(field.map_err(std::io::Error::other));
                    let mut head = Vec::new();
                    (&mut reader).take(8192).read_to_end(&mut head).await.map_err(|error| {
                        span.record("status", 400).record("message", tracing::field::display(&error));
                        (StatusCode::BAD_REQUEST, "the 'file' part could not be read")
                    })?;
                    let asset_type = match infer::get(&head).map(|kind| kind.matcher_type()) {
                        Some(infer::MatcherType::Audio) => MusicListAsset::ASSET_TYPE_AUDIO,
                        Some(infer::MatcherType::Image) => MusicListAsset::ASSET_TYPE_IMAGE,
                        Some(infer::MatcherType::Video) => MusicListAsset::ASSET_TYPE_VIDEO,
                        _ => {
                            span.record("status", 400).record("message", "the file is not audio, image or video");
                            return Err((StatusCode::BAD_REQUEST, "the file is not audio, image or video"));
                        }
                    };
                    let asset = Self::handle_post_list_asset(state.database.as_ref(), &state.fs_url, user_list_id.id, asset_type, name, head.as_slice().chain(reader))
                        .await
                        .map_err(|error| {
                            span.record("status", 500).record("message", error);
                            (StatusCode::INTERNAL_SERVER_ERROR, error)
                        })?;
                    span.record("status", 200);
                    let bytes = unsafe { std::slice::from_raw_parts(&asset as *const MusicListAsset as *const u8, 64) };
                    return Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())));
                }
            }
            span.record("status", 400).record("message", "no 'file' field in the form");
            Err((StatusCode::BAD_REQUEST, "no 'file' field in the form"))
        }

        pub async fn handle_post_list_asset(
            db_service: &(impl DbService + IdService),
            fs_url: &str,
            user_id: u64,
            asset_type: u8,
            name: [u8; 16],
            mut reader: impl AsyncRead + Unpin,
        ) -> Result<MusicListAsset, &'static str> {
            let name_len = match name.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => name.len(),
            };
            let file_name = std::str::from_utf8(&name[..name_len]).map_err(|_| "asset name is not utf-8")?;
            let mut found: [std::mem::MaybeUninit<MusicListAsset>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            if db_service
                .filter1000(
                    KIND_MUSIC_LIST_ASSET,
                    |asset: &MusicListAsset| asset.name == name,
                    &mut found,
                )
                .await?
                != 0
            {
                tracing::Span::current().record("message", tracing::field::display(file_name));
                return Err("asset name already exists");
            }

            let mut file = tokio::fs::File::create(std::path::Path::new(fs_url).join(file_name)).await.map_err(|error| {
                tracing::Span::current().record("message", tracing::field::display(&error));
                "asset file could not be created"
            })?;
            tokio::io::copy(&mut reader, &mut file).await.map_err(|error| {
                tracing::Span::current().record("message", tracing::field::display(&error));
                "asset file could not be written"
            })?;

            let next_id = db_service.next_id().await;
            let mut asset: MusicListAsset = unsafe { std::mem::zeroed() };
            asset.id = next_id.id();
            asset.kind = u16::from(KIND_MUSIC_LIST_ASSET);
            asset.user_id = user_id;
            asset.asset_type = asset_type;
            asset.name = name;
            db_service
                .create_with_id(unsafe {
                    std::slice::from_raw_parts(
                        (&asset as *const MusicListAsset) as *const u8,
                        64,
                    )
                })
                .await?;
            next_id.commit();
            asset.post_list_asset();
            Ok(asset)
        }

        pub fn put_list_asset(&mut self) {}

        pub fn patch_list_asset_user_id(&mut self) {}

        pub fn patch_list_asset_asset_type(&mut self) {}

        pub fn patch_list_asset_name(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct MusicListAssetLink {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub a_id: u64,        // Offset 16..24 (8 bytes)
        pub b_id: u64,        // Offset 24..32 (8 bytes)
        _pad: [u8; 32],       // Offset 32..64 (32 bytes)
    }

    impl MusicListAssetLink {
        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_A_ID: u32 = 1;
        pub const FIELD_B_ID: u32 = 2;

        pub fn passes<T: PartialOrd>(ops: u64, field: u32, actual: T, wanted: T) -> bool {
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_GT => actual > wanted,
                Self::OP_GTE => actual >= wanted,
                Self::OP_LT => actual < wanted,
                Self::OP_LTE => actual <= wanted,
                _ => false,
            }
        }

        pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
            Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
                && Self::passes(ops, Self::FIELD_A_ID, self.a_id, wanted.a_id)
                && Self::passes(ops, Self::FIELD_B_ID, self.b_id, wanted.b_id)
        }

        pub fn list_asset_link(&mut self) {}

        pub fn post_list_asset_link(&mut self) {}

        pub fn put_list_asset_link(&mut self) {}

        pub fn patch_list_asset_link_a_id(&mut self) {}

        pub fn patch_list_asset_link_b_id(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct MusicListLyrics {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub asset_id: u64,    // Offset 16..24 (8 bytes)
        pub lyrics_id: u64,   // Offset 24..32 (8 bytes)
        _pad: [u8; 32],       // Offset 32..64 (32 bytes)
    }

    impl MusicListLyrics {
        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_ASSET_ID: u32 = 1;
        pub const FIELD_LYRICS_ID: u32 = 2;

        pub fn passes<T: PartialOrd>(ops: u64, field: u32, actual: T, wanted: T) -> bool {
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_GT => actual > wanted,
                Self::OP_GTE => actual >= wanted,
                Self::OP_LT => actual < wanted,
                Self::OP_LTE => actual <= wanted,
                _ => false,
            }
        }

        pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
            Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
                && Self::passes(ops, Self::FIELD_ASSET_ID, self.asset_id, wanted.asset_id)
                && Self::passes(ops, Self::FIELD_LYRICS_ID, self.lyrics_id, wanted.lyrics_id)
        }

        pub fn list_lyrics(&mut self) {}

        pub fn post_list_lyrics(&mut self) {}

        pub fn put_list_lyrics(&mut self) {}

        pub fn patch_list_lyrics_asset_id(&mut self) {}

        pub fn patch_list_lyrics_lyrics_id(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct MusicListLine {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub lyrics_id: u64,   // Offset 16..24 (8 bytes)
        pub text: [u8; 16],   // Offset 24..40 (16 bytes)
        _pad: [u8; 24],       // Offset 40..64 (24 bytes)
    }

    impl MusicListLine {
        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;
        pub const OP_STARTS_WITH: u8 = 6;
        pub const OP_CONTAINS: u8 = 7;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_LYRICS_ID: u32 = 1;
        pub const FIELD_TEXT: u32 = 2;

        pub fn passes<T: PartialOrd>(ops: u64, field: u32, actual: T, wanted: T) -> bool {
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_GT => actual > wanted,
                Self::OP_GTE => actual >= wanted,
                Self::OP_LT => actual < wanted,
                Self::OP_LTE => actual <= wanted,
                _ => false,
            }
        }

        pub fn passes_text<const N: usize>(
            ops: u64,
            field: u32,
            actual: &[u8; N],
            wanted: &[u8; N],
        ) -> bool {
            let actual_len = match actual.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            let wanted_len = match wanted.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_STARTS_WITH => actual[..actual_len].starts_with(&wanted[..wanted_len]),
                Self::OP_CONTAINS => {
                    wanted_len == 0
                        || actual[..actual_len]
                            .windows(wanted_len)
                            .any(|window| window == &wanted[..wanted_len])
                }
                _ => false,
            }
        }

        pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
            Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
                && Self::passes(ops, Self::FIELD_LYRICS_ID, self.lyrics_id, wanted.lyrics_id)
                && Self::passes_text(ops, Self::FIELD_TEXT, &self.text, &wanted.text)
        }

        pub fn list_line(&mut self) {}

        pub fn post_list_line(&mut self) {}

        pub fn put_list_line(&mut self) {}

        pub fn patch_list_line_lyrics_id(&mut self) {}

        pub fn patch_list_line_text(&mut self) {}
    }
}

pub mod user {
    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct UserListOrg {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub name: [u8; 48],   // Offset 16..64 (48 bytes)
    }

    impl UserListOrg {
        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;
        pub const OP_STARTS_WITH: u8 = 6;
        pub const OP_CONTAINS: u8 = 7;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_NAME: u32 = 1;

        pub fn passes<T: PartialOrd>(ops: u64, field: u32, actual: T, wanted: T) -> bool {
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_GT => actual > wanted,
                Self::OP_GTE => actual >= wanted,
                Self::OP_LT => actual < wanted,
                Self::OP_LTE => actual <= wanted,
                _ => false,
            }
        }

        pub fn passes_text<const N: usize>(
            ops: u64,
            field: u32,
            actual: &[u8; N],
            wanted: &[u8; N],
        ) -> bool {
            let actual_len = match actual.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            let wanted_len = match wanted.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_STARTS_WITH => actual[..actual_len].starts_with(&wanted[..wanted_len]),
                Self::OP_CONTAINS => {
                    wanted_len == 0
                        || actual[..actual_len]
                            .windows(wanted_len)
                            .any(|window| window == &wanted[..wanted_len])
                }
                _ => false,
            }
        }

        pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
            Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
                && Self::passes_text(ops, Self::FIELD_NAME, &self.name, &wanted.name)
        }

        pub fn list_org(&mut self) {}

        pub fn post_list_org(&mut self) {}

        pub fn put_list_org(&mut self) {}

        pub fn patch_list_org_name(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct UserListId {
        pub id: u64,            // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,          // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],   // Offset 10..16 (6 bytes - Header Total: 16B)
        pub user_type: u8,      // Offset 16..17 (1 byte)
        pub password: [u8; 32], // Offset 17..49 (32 bytes)
        _pad: [u8; 15],         // Offset 49..64 (15 bytes)
    }

    impl UserListId {
        pub const USER_TYPE_SERVICE_USER: u8 = 0;
        pub const USER_TYPE_STAFF: u8 = 1;
        pub const USER_TYPE_CANDIDATE: u8 = 2;
        pub const USER_TYPE_MANAGEMENT: u8 = 3;
        pub const USER_TYPE_COMPANY: u8 = 4;

        pub const MASK_USER_TYPE_SERVICE_USER: u8 = 1 << Self::USER_TYPE_SERVICE_USER;
        pub const MASK_USER_TYPE_STAFF: u8 = 1 << Self::USER_TYPE_STAFF;
        pub const MASK_USER_TYPE_CANDIDATE: u8 = 1 << Self::USER_TYPE_CANDIDATE;
        pub const MASK_USER_TYPE_MANAGEMENT: u8 = 1 << Self::USER_TYPE_MANAGEMENT;
        pub const MASK_USER_TYPE_COMPANY: u8 = 1 << Self::USER_TYPE_COMPANY;

        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_USER_TYPE: u32 = 1;
        pub const FIELD_PASSWORD: u32 = 2;

        pub fn passes<T: PartialOrd>(ops: u64, field: u32, actual: T, wanted: T) -> bool {
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                _ if field == Self::FIELD_PASSWORD => false,
                Self::OP_GT => actual > wanted,
                Self::OP_GTE => actual >= wanted,
                Self::OP_LT => actual < wanted,
                Self::OP_LTE => actual <= wanted,
                _ => false,
            }
        }

        pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
            Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
                && Self::passes(ops, Self::FIELD_USER_TYPE, self.user_type, wanted.user_type)
                && Self::passes(ops, Self::FIELD_PASSWORD, self.password, wanted.password)
        }

        pub fn list_id(&mut self) {
            self.password = [0; 32];
        }

        pub fn post_list_id(&mut self) {}

        pub fn put_list_id(&mut self) {}

        pub fn patch_list_id_user_type(&mut self) {}

        pub fn patch_list_id_password(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct UserListOrgLink {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub org_id: u64,      // Offset 16..24 (8 bytes)
        pub b_id: u64,        // Offset 24..32 (8 bytes)
        pub b_kind: u8,       // Offset 32..33 (1 byte)
        _pad: [u8; 31],       // Offset 33..64 (31 bytes)
    }

    impl UserListOrgLink {
        pub const B_KIND_USER: u8 = 0;
        pub const B_KIND_SHIFT: u8 = 1;
        pub const B_KIND_WHITELIST: u8 = 2;
        pub const B_KIND_ROTA: u8 = 3;

        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_ORG_ID: u32 = 1;
        pub const FIELD_B_ID: u32 = 2;
        pub const FIELD_B_KIND: u32 = 3;

        pub fn passes<T: PartialOrd>(ops: u64, field: u32, actual: T, wanted: T) -> bool {
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_GT => actual > wanted,
                Self::OP_GTE => actual >= wanted,
                Self::OP_LT => actual < wanted,
                Self::OP_LTE => actual <= wanted,
                _ => false,
            }
        }

        pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
            Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
                && Self::passes(ops, Self::FIELD_ORG_ID, self.org_id, wanted.org_id)
                && Self::passes(ops, Self::FIELD_B_ID, self.b_id, wanted.b_id)
                && Self::passes(ops, Self::FIELD_B_KIND, self.b_kind, wanted.b_kind)
        }

        pub fn list_org_link(&mut self) {}

        pub fn post_list_org_link(&mut self) {}

        pub fn put_list_org_link(&mut self) {}

        pub fn patch_list_org_link_org_id(&mut self) {}

        pub fn patch_list_org_link_b_id(&mut self) {}

        pub fn patch_list_org_link_b_kind(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct UserListPersonal {
        pub id: u64,              // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,            // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],     // Offset 10..16 (6 bytes - Header Total: 16B)
        pub user_id: u64,         // Offset 16..24 (8 bytes - the UserListId this belongs to)
        pub date_of_birth: u16,   // Offset 24..26 (2 bytes - date of birth bitmask)
        pub gender: u8,           // Offset 26..27 (1 byte)
        pub first_name: [u8; 12], // Offset 27..39 (12 bytes)
        pub last_name: [u8; 12],  // Offset 39..51 (12 bytes)
        _pad: [u8; 13],           // Offset 51..64 (13 bytes)
    }

    impl UserListPersonal {
        pub const GENDER_FEMALE: u8 = 0;
        pub const GENDER_MALE: u8 = 1;

        pub const DATE_OF_BIRTH_YEAR_FROM: u16 = 1900;
        pub const SHIFT_DATE_OF_BIRTH_MONTH: u16 = 5;
        pub const SHIFT_DATE_OF_BIRTH_YEAR: u16 = 9;
        pub const MASK_DATE_OF_BIRTH_DAY: u16 = 0x1F;
        pub const MASK_DATE_OF_BIRTH_MONTH: u16 = 0xF << Self::SHIFT_DATE_OF_BIRTH_MONTH;
        pub const MASK_DATE_OF_BIRTH_YEAR: u16 = 0x7F << Self::SHIFT_DATE_OF_BIRTH_YEAR;

        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;
        pub const OP_STARTS_WITH: u8 = 6;
        pub const OP_CONTAINS: u8 = 7;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_USER_ID: u32 = 1;
        pub const FIELD_DATE_OF_BIRTH: u32 = 2;
        pub const FIELD_GENDER: u32 = 3;
        pub const FIELD_FIRST_NAME: u32 = 4;
        pub const FIELD_LAST_NAME: u32 = 5;

        pub fn passes<T: PartialOrd>(ops: u64, field: u32, actual: T, wanted: T) -> bool {
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_GT => actual > wanted,
                Self::OP_GTE => actual >= wanted,
                Self::OP_LT => actual < wanted,
                Self::OP_LTE => actual <= wanted,
                _ => false,
            }
        }

        pub fn passes_text<const N: usize>(
            ops: u64,
            field: u32,
            actual: &[u8; N],
            wanted: &[u8; N],
        ) -> bool {
            let actual_len = match actual.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            let wanted_len = match wanted.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_STARTS_WITH => actual[..actual_len].starts_with(&wanted[..wanted_len]),
                Self::OP_CONTAINS => {
                    wanted_len == 0
                        || actual[..actual_len]
                            .windows(wanted_len)
                            .any(|window| window == &wanted[..wanted_len])
                }
                _ => false,
            }
        }

        pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
            Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
                && Self::passes(ops, Self::FIELD_USER_ID, self.user_id, wanted.user_id)
                && Self::passes(
                    ops,
                    Self::FIELD_DATE_OF_BIRTH,
                    self.date_of_birth,
                    wanted.date_of_birth,
                )
                && Self::passes(ops, Self::FIELD_GENDER, self.gender, wanted.gender)
                && Self::passes_text(
                    ops,
                    Self::FIELD_FIRST_NAME,
                    &self.first_name,
                    &wanted.first_name,
                )
                && Self::passes_text(
                    ops,
                    Self::FIELD_LAST_NAME,
                    &self.last_name,
                    &wanted.last_name,
                )
        }

        pub fn list_personal(&mut self) {}

        pub fn post_list_personal(&mut self) {}

        pub fn put_list_personal(&mut self) {}

        pub fn patch_list_personal_user_id(&mut self) {}

        pub fn patch_list_personal_date_of_birth(&mut self) {}

        pub fn patch_list_personal_gender(&mut self) {}

        pub fn patch_list_personal_first_name(&mut self) {}

        pub fn patch_list_personal_last_name(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct UserListMeta {
        pub id: u64,                        // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,                      // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],               // Offset 10..16 (6 bytes - Header Total: 16B)
        pub user_id: u64,                   // Offset 16..24 (8 bytes - the UserListId this belongs to)
        pub availability: u64,              // Offset 24..32 (8 bytes)
        pub break_mins: u16,                // Offset 32..34 (2 bytes)
        pub break_required_after_mins: u16, // Offset 34..36 (2 bytes)
        pub transport: u8,                  // Offset 36..37 (1 byte)
        pub distinct_staff_per_day: u8,     // Offset 37..38 (1 byte)
        pub staff_call_per_day: u8,         // Offset 38..39 (1 byte)
        pub username: [u8; 12],             // Offset 39..51 (12 bytes)
        _pad: [u8; 13],                     // Offset 51..64 (13 bytes)
    }

    impl UserListMeta {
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

        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;
        pub const OP_STARTS_WITH: u8 = 6;
        pub const OP_CONTAINS: u8 = 7;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_USER_ID: u32 = 1;
        pub const FIELD_AVAILABILITY: u32 = 2;
        pub const FIELD_BREAK_MINS: u32 = 3;
        pub const FIELD_BREAK_REQUIRED_AFTER_MINS: u32 = 4;
        pub const FIELD_TRANSPORT: u32 = 5;
        pub const FIELD_DISTINCT_STAFF_PER_DAY: u32 = 6;
        pub const FIELD_STAFF_CALL_PER_DAY: u32 = 7;
        pub const FIELD_USERNAME: u32 = 8;

        pub fn passes<T: PartialOrd>(ops: u64, field: u32, actual: T, wanted: T) -> bool {
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_GT => actual > wanted,
                Self::OP_GTE => actual >= wanted,
                Self::OP_LT => actual < wanted,
                Self::OP_LTE => actual <= wanted,
                _ => false,
            }
        }

        pub fn passes_text<const N: usize>(
            ops: u64,
            field: u32,
            actual: &[u8; N],
            wanted: &[u8; N],
        ) -> bool {
            let actual_len = match actual.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            let wanted_len = match wanted.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_STARTS_WITH => actual[..actual_len].starts_with(&wanted[..wanted_len]),
                Self::OP_CONTAINS => {
                    wanted_len == 0
                        || actual[..actual_len]
                            .windows(wanted_len)
                            .any(|window| window == &wanted[..wanted_len])
                }
                _ => false,
            }
        }

        pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
            Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
                && Self::passes(ops, Self::FIELD_USER_ID, self.user_id, wanted.user_id)
                && Self::passes(
                    ops,
                    Self::FIELD_AVAILABILITY,
                    self.availability,
                    wanted.availability,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_BREAK_MINS,
                    self.break_mins,
                    wanted.break_mins,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_BREAK_REQUIRED_AFTER_MINS,
                    self.break_required_after_mins,
                    wanted.break_required_after_mins,
                )
                && Self::passes(ops, Self::FIELD_TRANSPORT, self.transport, wanted.transport)
                && Self::passes(
                    ops,
                    Self::FIELD_DISTINCT_STAFF_PER_DAY,
                    self.distinct_staff_per_day,
                    wanted.distinct_staff_per_day,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_STAFF_CALL_PER_DAY,
                    self.staff_call_per_day,
                    wanted.staff_call_per_day,
                )
                && Self::passes_text(ops, Self::FIELD_USERNAME, &self.username, &wanted.username)
        }

        pub fn list_meta(&mut self) {}

        pub fn post_list_meta(&mut self) {}

        pub fn put_list_meta(&mut self) {}

        pub fn patch_list_meta_user_id(&mut self) {}

        pub fn patch_list_meta_availability(&mut self) {}

        pub fn patch_list_meta_break_mins(&mut self) {}

        pub fn patch_list_meta_break_required_after_mins(&mut self) {}

        pub fn patch_list_meta_transport(&mut self) {}

        pub fn patch_list_meta_distinct_staff_per_day(&mut self) {}

        pub fn patch_list_meta_staff_call_per_day(&mut self) {}

        pub fn patch_list_meta_username(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct UserListAddress {
        pub id: u64,            // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,          // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],   // Offset 10..16 (6 bytes - Header Total: 16B)
        pub user_id: u64,       // Offset 16..24 (8 bytes - the UserListId this belongs to)
        pub address1: [u8; 12], // Offset 24..36 (12 bytes)
        pub address2: [u8; 10], // Offset 36..46 (10 bytes)
        pub town: [u8; 8],      // Offset 46..54 (8 bytes)
        pub postcode: [u8; 8],  // Offset 54..62 (8 bytes)
        pub country: [u8; 2],   // Offset 62..64 (2 bytes)
    }

    impl UserListAddress {
        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;
        pub const OP_STARTS_WITH: u8 = 6;
        pub const OP_CONTAINS: u8 = 7;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_USER_ID: u32 = 1;
        pub const FIELD_ADDRESS1: u32 = 2;
        pub const FIELD_ADDRESS2: u32 = 3;
        pub const FIELD_TOWN: u32 = 4;
        pub const FIELD_POSTCODE: u32 = 5;
        pub const FIELD_COUNTRY: u32 = 6;

        pub fn passes<T: PartialOrd>(ops: u64, field: u32, actual: T, wanted: T) -> bool {
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_GT => actual > wanted,
                Self::OP_GTE => actual >= wanted,
                Self::OP_LT => actual < wanted,
                Self::OP_LTE => actual <= wanted,
                _ => false,
            }
        }

        pub fn passes_text<const N: usize>(
            ops: u64,
            field: u32,
            actual: &[u8; N],
            wanted: &[u8; N],
        ) -> bool {
            let actual_len = match actual.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            let wanted_len = match wanted.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_STARTS_WITH => actual[..actual_len].starts_with(&wanted[..wanted_len]),
                Self::OP_CONTAINS => {
                    wanted_len == 0
                        || actual[..actual_len]
                            .windows(wanted_len)
                            .any(|window| window == &wanted[..wanted_len])
                }
                _ => false,
            }
        }

        pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
            Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
                && Self::passes(ops, Self::FIELD_USER_ID, self.user_id, wanted.user_id)
                && Self::passes_text(ops, Self::FIELD_ADDRESS1, &self.address1, &wanted.address1)
                && Self::passes_text(ops, Self::FIELD_ADDRESS2, &self.address2, &wanted.address2)
                && Self::passes_text(ops, Self::FIELD_TOWN, &self.town, &wanted.town)
                && Self::passes_text(ops, Self::FIELD_POSTCODE, &self.postcode, &wanted.postcode)
                && Self::passes_text(ops, Self::FIELD_COUNTRY, &self.country, &wanted.country)
        }

        pub fn list_address(&mut self) {}

        pub fn post_list_address(&mut self) {}

        pub fn put_list_address(&mut self) {}

        pub fn patch_list_address_user_id(&mut self) {}

        pub fn patch_list_address_address1(&mut self) {}

        pub fn patch_list_address_address2(&mut self) {}

        pub fn patch_list_address_town(&mut self) {}

        pub fn patch_list_address_postcode(&mut self) {}

        pub fn patch_list_address_country(&mut self) {}
    }

    pub mod middleware {
        use axum::http::StatusCode;

        use super::super::db_service::DbService;
        use super::UserListId;
        use super::super::super::kind::KIND_USER_LIST_ID;

        pub(crate) async fn require(
            db_service: &impl DbService,
            token: &str,
            span: &tracing::Span,
            user_type_mask: u8,
            message: &'static str,
        ) -> Result<UserListId, (StatusCode, &'static str)> {
            let mut me: UserListId = unsafe { std::mem::zeroed() };
            me.password
                .get_mut(..token.len())
                .ok_or_else(|| {
                    span.record("status", 401).record("message", "no user with this password");
                    (StatusCode::UNAUTHORIZED, "no user with this password")
                })?
                .copy_from_slice(token.as_bytes());
            let mut found: [std::mem::MaybeUninit<UserListId>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let count = db_service
                .filter1000(KIND_USER_LIST_ID, |user_list_id: &UserListId| user_list_id.passes_filter(&me, (UserListId::OP_EQ as u64) << (3 * UserListId::FIELD_PASSWORD)), &mut found)
                .await
                .map_err(|error| {
                    span.record("status", 500).record("message", error);
                    (StatusCode::INTERNAL_SERVER_ERROR, error)
                })?;
            if count == 0 {
                span.record("status", 401).record("message", "no user with this password");
                return Err((StatusCode::UNAUTHORIZED, "no user with this password"));
            }
            let mut user = unsafe { found[0].assume_init_read() };
            user.list_id();
            span.record("user", tracing::field::display(&user.id));
            if user_type_mask & (1 << user.user_type) == 0 {
                span.record("status", 403).record("message", message);
                return Err((StatusCode::FORBIDDEN, message));
            }
            Ok(user)
        }
    }
}

pub mod travel {
    use axum::body::Bytes;
    use axum::extract::State;
    use axum::http::StatusCode;
    use chrono::NaiveTime;
    use chrono::TimeDelta;
    use chrono::Utc;
    use motis_service::apis::configuration::Configuration;
    use motis_service::apis::routing_api;
    use motis_service::models::Mode;
    use std::sync::Arc;
    use tokio::task::JoinSet;

    use super::commands::serve::AppState;

    const FIRST_DEPARTURE_MINUTES: u32 = 5 * 60;
    const LAST_DEPARTURE_MINUTES: u32 = 23 * 60;
    const STEP_MINUTES: u32 = 15;
    const WALK_SPEED_METERS_PER_SECOND: f64 = 1.0;
    const BIKE_SPEED_METERS_PER_SECOND: f64 = 12.0 / 3.6;
    const MAX_TRIP_SECONDS: i64 = 90 * 60;
    const ACCESS_MAX_SECONDS: i32 = 30 * 60;

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct TravelComputeJourneyDto {
        presence_mask: u64,
        pub from_lat: f64,
        pub from_long: f64,
        pub to_lat: f64,
        pub to_long: f64,
        departure_time: i64,
        pub date: i32,
        pub travel_mins: i32,
        pub transport: u8,
        _pad: [u8; 7],
    }

    impl TravelComputeJourneyDto {
        pub const TRANSPORT_PUBLIC: u8 = 0;
        pub const TRANSPORT_CAR1: u8 = 1;
        pub const TRANSPORT_SCOOTER0: u8 = 2;
        pub const TRANSPORT_BIKE0: u8 = 3;

        pub const MASK_DEPARTURE_TIME: u64 = 1 << 0;

        #[inline(always)]
        pub fn departure_time(&self) -> Option<i64> {
            if (self.presence_mask & Self::MASK_DEPARTURE_TIME) != 0 {
                Some(self.departure_time)
            } else {
                None
            }
        }

        #[inline(always)]
        pub fn set_departure_time(&mut self, departure_time: Option<i64>) {
            match departure_time {
                Some(value) => {
                    self.departure_time = value;
                    self.presence_mask |= Self::MASK_DEPARTURE_TIME;
                }
                None => {
                    self.departure_time = 0;
                    self.presence_mask &= !Self::MASK_DEPARTURE_TIME;
                }
            }
        }

        #[tracing::instrument(
            skip_all,
            fields(
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_compute_journey(
            State(state): State<AppState>,
            body: Bytes,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            let span = tracing::Span::current();
            if body.len() != 64 {
                span.record("status", 400).record("message", tracing::field::display(format_args!("PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride, got {}", body.len())));
                return Err((StatusCode::BAD_REQUEST, "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride"));
            }
            let travel_compute_journey_dto: TravelComputeJourneyDto = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const TravelComputeJourneyDto) };
            let travels = Self::handle_compute_journey(&state.motis_url, travel_compute_journey_dto)
                .await
                .map_err(|error| {
                    span.record("status", 502).record("message", error);
                    (StatusCode::BAD_GATEWAY, error)
                })?;
            let bytes = unsafe { std::slice::from_raw_parts(travels.as_ptr() as *const u8, travels.len() * 64) };
            Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
        }

        pub async fn handle_compute_journey(motis_url: &str, travel_compute_journey_dto: TravelComputeJourneyDto) -> Result<Vec<TravelComputeJourneyDto>, &'static str> {
            use chrono::TimeZone;
            let date = match travel_compute_journey_dto.date {
                0 => Utc::now().date_naive(),
                days => chrono::DateTime::from_timestamp(i64::from(days) * 86_400, 0)
                    .ok_or_else(|| {
                        tracing::Span::current().record("message", tracing::field::display(format_args!("date {days} is out of range")));
                        "a date is out of range"
                    })?
                    .date_naive(),
            };
            let mut travel: TravelComputeJourneyDto = unsafe { std::mem::zeroed() };
            travel.from_lat = travel_compute_journey_dto.from_lat;
            travel.from_long = travel_compute_journey_dto.from_long;
            travel.to_lat = travel_compute_journey_dto.to_lat;
            travel.to_long = travel_compute_journey_dto.to_long;
            let configuration = Arc::new({
                let mut c = Configuration::new();
                c.base_path = motis_url.trim_end_matches('/').to_string();
                c
            });

            let direct = [
                (TravelComputeJourneyDto::TRANSPORT_PUBLIC, Mode::Walk, Some(WALK_SPEED_METERS_PER_SECOND), None),
                (TravelComputeJourneyDto::TRANSPORT_CAR1, Mode::Car, None, None),
                (TravelComputeJourneyDto::TRANSPORT_SCOOTER0, Mode::Car, None, None),
                (TravelComputeJourneyDto::TRANSPORT_BIKE0, Mode::Bike, None, Some(BIKE_SPEED_METERS_PER_SECOND)),
            ]
            .into_iter()
            .map(|(transport, mode, pedestrian_speed, cycling_speed)| {
                let configuration = configuration.clone();
                async move {
                    let from_place = format!("{},{}", travel.from_lat, travel.from_long);
                    let to_place = format!("{},{}", travel.to_lat, travel.to_long);
                    let response = routing_api::plan(
                        &configuration,
                        &from_place,
                        &to_place,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        pedestrian_speed,
                        cycling_speed,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        Some(false),
                        None,
                        None,
                        Some(vec![mode]),
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        Some(MAX_TRIP_SECONDS as i32),
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                    )
                    .await?;
                    Ok::<Option<TravelComputeJourneyDto>, motis_service::apis::Error<routing_api::PlanError>>(
                        response
                            .direct
                            .iter()
                            .map(|i| i.duration as i64)
                            .min()
                            .filter(|secs| *secs > 0 && *secs <= MAX_TRIP_SECONDS)
                            .map(|secs| TravelComputeJourneyDto {
                                transport,
                                travel_mins: ((secs + 30) / 60) as i32,
                                ..travel
                            }),
                    )
                }
            })
            .collect::<JoinSet<_>>()
            .join_all()
            .await;

            let transit = (FIRST_DEPARTURE_MINUTES..=LAST_DEPARTURE_MINUTES)
                .step_by(STEP_MINUTES as usize)
                .map(|minutes| {
                    let departure = Utc.from_utc_datetime(
                        &(date.and_time(NaiveTime::MIN) + TimeDelta::minutes(minutes as i64)),
                    );
                    let configuration = configuration.clone();
                    async move {
                        let from_place = format!("{},{}", travel.from_lat, travel.from_long);
                        let to_place = format!("{},{}", travel.to_lat, travel.to_long);
                        let response = routing_api::plan(
                            &configuration,
                            &from_place,
                            &to_place,
                            None,
                            None,
                            None,
                            Some(departure.fixed_offset()),
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            Some(WALK_SPEED_METERS_PER_SECOND),
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            Some(false),
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            Some(ACCESS_MAX_SECONDS),
                            Some(ACCESS_MAX_SECONDS),
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                            None,
                        )
                        .await?;
                        Ok::<Option<TravelComputeJourneyDto>, motis_service::apis::Error<routing_api::PlanError>>(
                            response
                                .itineraries
                                .iter()
                                .min_by_key(|i| i.end_time)
                                .map(|i| (i.start_time.with_timezone(&Utc), (i.end_time - i.start_time).num_seconds()))
                                .filter(|(_, secs)| *secs > 0 && *secs <= MAX_TRIP_SECONDS)
                                .map(|(start_time, secs)| {
                                    let mut transit = TravelComputeJourneyDto {
                                        transport: TravelComputeJourneyDto::TRANSPORT_PUBLIC,
                                        travel_mins: ((secs + 30) / 60) as i32,
                                        ..travel
                                    };
                                    transit.set_departure_time(Some(start_time.timestamp()));
                                    transit
                                }),
                        )
                    }
                })
                .collect::<JoinSet<_>>()
                .join_all()
                .await;

            direct
                .into_iter()
                .chain(transit)
                .collect::<Result<Vec<Option<TravelComputeJourneyDto>>, motis_service::apis::Error<routing_api::PlanError>>>()
                .map(|travels| travels.into_iter().flatten().collect())
                .map_err(|error| {
                    tracing::Span::current().record("message", tracing::field::display(&error));
                    "motis could not plan a journey"
                })
        }
    }
}

pub mod db_service {
    pub const KIND_OFFSET: usize = 8;

    pub unsafe trait FixedNativeRecord: Copy + Send + Sync + 'static {}

    unsafe impl<T: Copy + Send + Sync + 'static> FixedNativeRecord for T {}

    pub trait DbService {
        /// Save a record by reference. Returns assigned numeric ID.
        async fn create_with_id(&self, record: &[u8]) -> Result<(), &'static str>;

        /// Overwrite a record at an exact ID via O(1) memory offset arithmetic.
        async fn update_with_id(&self, id: u64, record: &[u8]) -> Result<(), &'static str>;

        /// Zero-copy fetch pointing straight into memory (`base_ptr + id * size`).
        async fn id<'a, T: FixedNativeRecord>(&'a self, id: u64) -> Result<Option<T>, &'static str>;

        /// Read up to 1000 contiguous records into a caller-provided output slice.
        async fn limit1000<'a, T: FixedNativeRecord>(
            &'a self,
            kind: u8,
            out_buffer: &mut [std::mem::MaybeUninit<T>; 1000],
        ) -> Result<usize, &'static str>;

        /// Filter records natively using a closure predicate evaluated directly in L1 cache.
        async fn filter1000<'a, T: FixedNativeRecord, F>(
            &'a self,
            kind: u8,
            predicate: F,
            out_buffer: &mut [std::mem::MaybeUninit<T>; 1000],
        ) -> Result<usize, &'static str>
        where
            F: Fn(&T) -> bool + Send + Sync;
    }
}

pub mod id_service {
    pub trait IdService {
        type Error: std::error::Error + Send + Sync + 'static;
        /// Reads current highest sequence ID for entity and returns the next one, 1 if not initialized
        async fn next_id(&self) -> NextId<'_>;
    }

    pub struct NextId<'a> {
        id: tokio::sync::MutexGuard<'a, u64>,
    }

    impl<'a> NextId<'a> {
        pub fn new(current_id: tokio::sync::MutexGuard<'a, u64>) -> Self {
            Self { id: current_id }
        }

        pub fn id(&self) -> u64 {
            *self.id
        }

        pub fn commit(mut self) {
            *self.id += 1;
        }
    }
}

pub mod file {
    use std::convert::Infallible;
    use std::mem;
    use std::path::PathBuf;
    use tokio::fs::{File, OpenOptions};
    use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt, SeekFrom};
    use tokio::sync::Mutex;

    pub struct FileDbService {
        file: Mutex<File>,
        current_id: Mutex<u64>,
    }

    impl FileDbService {
        pub async fn new(base_dir: &str) -> Result<Self, std::io::Error> {
            let path = PathBuf::from(base_dir).join("64");
            if let Some(parent) = path.parent() {
                if !parent.exists() && !parent.as_os_str().is_empty() {
                    tokio::fs::create_dir_all(parent).await?;
                }
            }

            let mut file = OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .open(path)
                .await?;

            let file_len = file.seek(SeekFrom::End(0)).await?;
            let current_id = file_len / 64;

            Ok(Self {
                file: Mutex::new(file),
                current_id: Mutex::new(current_id),
            })
        }
    }

    impl super::db_service::DbService for FileDbService {
        /// Async O(1) Stride Write: Seeks asynchronously to `id * size_of::<T>()`
        /// and writes the raw byte slice directly from stack memory.
        async fn create_with_id(&self, record: &[u8]) -> Result<(), &'static str> {
            let mut file = self.file.lock().await;

            if record.len() != 64 {
                return Err("Unexpected");
            }

            let file_len = file.seek(SeekFrom::End(0)).await.map_err(|_| "Unexpected")?;
            let assigned_id = file_len / 64;

            file.write_all(record).await.map_err(|_| "Unexpected")?;
            file.flush().await.map_err(|_| "Unexpected")?;

            Ok(())
        }

        async fn update_with_id(&self, id:u64, record: &[u8]) -> Result<(), &'static str> {
            let mut file = self.file.lock().await;

            if record.len() != 64 {
                return Err("Unexpected");
            }

            let offset = id * 64;

            let file_len = file.seek(SeekFrom::End(0)).await.map_err(|_| "Unexpected")?;
            if offset + 64 > file_len {
                return Err("NotFound");
            }

            file.seek(SeekFrom::Start(offset)).await.map_err(|_| "Unexpected")?;

            file.write_all(record).await.map_err(|_| "Unexpected")?;
            file.flush().await.map_err(|_| "Unexpected")?;

            Ok(())
        }

        /// Async Fetch by ID: Seeks to `id * size_of::<T>()` and copies raw bytes
        /// into a value on the stack.
        async fn id<'a, T: super::db_service::FixedNativeRecord>(&'a self, id: u64) -> Result<Option<T>, &'static str> {
            let mut file = self.file.lock().await;

            let stride = mem::size_of::<T>() as u64;
            let offset = id * stride;

            let file_len = file.seek(SeekFrom::End(0)).await.map_err(|_| "Unexpected")?;
            if offset + stride > file_len {
                return Ok(None);
            }

            file.seek(SeekFrom::Start(offset)).await.map_err(|_| "Unexpected")?;

            let mut record = mem::MaybeUninit::<T>::uninit();
            let bytes = unsafe {
                std::slice::from_raw_parts_mut(record.as_mut_ptr() as *mut u8, mem::size_of::<T>())
            };

            file.read_exact(bytes).await.map_err(|_| "Unexpected")?;

            Ok(Some(unsafe { record.assume_init() }))
        }

        /// Async Cache-Line Scan: Sweeps the file and keeps up to 1000 rows of this kind.
        async fn limit1000<'a, T: super::db_service::FixedNativeRecord>(
            &'a self,
            kind: u8,
            out_buffer: &mut [std::mem::MaybeUninit<T>; 1000],
        ) -> Result<usize, &'static str> {
            let mut file = self.file.lock().await;
            let stride = mem::size_of::<T>();
            let file_len = file.seek(SeekFrom::End(0)).await.map_err(|_| "Unexpected")? as usize;
            file.seek(SeekFrom::Start(0)).await.map_err(|_| "Unexpected")?;

            let records_per_chunk = ((1 << 20) / stride).max(1);
            let mut chunk = vec![0u8; records_per_chunk * stride];
            let mut remaining = file_len / stride;
            let mut count = 0;

            while remaining > 0 && count < 1000 {
                let records = records_per_chunk.min(remaining);
                file.read_exact(&mut chunk[..records * stride]).await.map_err(|_| "Unexpected")?;
                remaining -= records;
                for bytes in chunk[..records * stride].chunks_exact(stride) {
                    if bytes[super::db_service::KIND_OFFSET] != kind {
                        continue;
                    }
                    out_buffer[count].write(unsafe { std::ptr::read_unaligned(bytes.as_ptr() as *const T) });
                    count += 1;
                    if count == 1000 {
                        break;
                    }
                }
            }

            Ok(count)
        }

        /// Async Cache-Line Filter: Sweeps binary file asynchronously and evaluates closure.
        async fn filter1000<'a, T: super::db_service::FixedNativeRecord, F:Fn(&T) -> bool + Send + Sync>(
            &'a self,
            kind: u8,
            predicate: F,
            out_buffer: &mut [std::mem::MaybeUninit<T>; 1000],
        ) -> Result<usize, &'static str> {
            let mut file = self.file.lock().await;
            let stride = mem::size_of::<T>();
            let file_len = file.seek(SeekFrom::End(0)).await.map_err(|_| "Unexpected")? as usize;
            file.seek(SeekFrom::Start(0)).await.map_err(|_| "Unexpected")?;

            let records_per_chunk = ((1 << 20) / stride).max(1);
            let mut chunk = vec![0u8; records_per_chunk * stride];
            let mut remaining = file_len / stride;
            let mut count = 0;

            while remaining > 0 && count < 1000 {
                let records = records_per_chunk.min(remaining);
                file.read_exact(&mut chunk[..records * stride]).await.map_err(|_| "Unexpected")?;
                remaining -= records;
                for bytes in chunk[..records * stride].chunks_exact(stride) {
                    if bytes[super::db_service::KIND_OFFSET] != kind {
                        continue;
                    }
                    let record =unsafe { std::ptr::read_unaligned(bytes.as_ptr() as *const T) };
                    if predicate(&record) {
                        out_buffer[count].write(record);
                        count += 1;
                        if count == 1000 {
                            break;
                        }
                    }
                }
            }

            Ok(count)
        }
    }

    impl super::id_service::IdService for FileDbService {
        type Error = Infallible;

        async fn next_id(&self) -> super::id_service::NextId<'_> {
            super::id_service::NextId::new(self.current_id.lock().await)
        }
    }
}

pub mod commands {
    pub mod solve_rota {
        use super::super::db_service::DbService;
        use super::super::care::CareListHoliday;
        use super::super::care::CareListShift;
        use super::super::care::CareListSlot;
        use super::super::care::CareListWeight;
        use super::super::care::CareListWhitelist;
        use super::super::geo::GeoListGeo;
        use super::super::travel::TravelComputeJourneyDto;
        use super::super::user::UserListAddress;
        use super::super::user::UserListMeta;
        use super::super::user::UserListOrgLink;
        use super::super::user::UserListPersonal;
        use super::super::super::kind::KIND_CARE_LIST_HOLIDAY;
        use super::super::super::kind::KIND_CARE_LIST_SHIFT;
        use super::super::super::kind::KIND_CARE_LIST_SLOT;
        use super::super::super::kind::KIND_CARE_LIST_WEIGHT;
        use super::super::super::kind::KIND_CARE_LIST_WHITELIST;
        use super::super::super::kind::KIND_GEO_LIST_GEO;
        use super::super::super::kind::KIND_USER_LIST_ADDRESS;
        use super::super::super::kind::KIND_USER_LIST_META;
        use super::super::super::kind::KIND_USER_LIST_ORG_LINK;
        use super::super::super::kind::KIND_USER_LIST_PERSONAL;

        pub async fn command(
            rota_id: u64,
            shifts: Vec<CareListSlot>,
            whitelists: Vec<CareListWhitelist>,
            holidays: Vec<CareListHoliday>,
            rota_shifts: Vec<CareListShift>,
            addresses: Vec<UserListAddress>,
            personals: Vec<UserListPersonal>,
            metas: Vec<UserListMeta>,
            travels: Vec<TravelComputeJourneyDto>,
            coords: Vec<GeoListGeo>,
            weights: Vec<CareListWeight>,
            weight_solver_max_seconds: i32,
            weight_solver_workers: i32,
        ) -> Result<Vec<CareListShift>, Box<dyn std::error::Error + Send + Sync>> {
            let staffs = whitelists
                .iter()
                .filter(|whitelist| whitelist.b_kind == CareListWhitelist::B_KIND_SHIFT)
                .map(|whitelist| whitelist.staff_id)
                .collect::<std::collections::BTreeSet<u64>>()
                .into_iter()
                .collect::<Vec<_>>();
            let service_users = shifts.iter().map(|shift| shift.user_id).collect::<std::collections::BTreeSet<u64>>().into_iter().collect::<Vec<_>>();
            let solved = solver(
                rota_id,
                &shifts,
                &staffs,
                &service_users,
                &whitelists,
                &holidays,
                &rota_shifts,
                &addresses,
                &personals,
                &metas,
                &travels,
                &coords,
                &weights,
                weight_solver_max_seconds,
                weight_solver_workers,
            )
            .await?;
            solved.iter().for_each(|rota_shift| {
                tracing::info!(
                    shift = rota_shift.slot_id,
                    staff = rota_shift.staff_id,
                    start_time = rota_shift.start_time,
                    end_time = rota_shift.end_time,
                    status = rota_shift.status
                )
            });
            Ok(solved)
        }

        pub async fn args(
            shift_db_service: &impl DbService,
            whitelist_db_service: &impl DbService,
            holiday_db_service: &impl DbService,
            rota_shift_db_service: &impl DbService,
            org_link_db_service: &impl DbService,
            address_db_service: &impl DbService,
            personal_db_service: &impl DbService,
            meta_db_service: &impl DbService,
            weight_db_service: &impl DbService,
            geo_db_service: &impl DbService,
            motis_url: &str,
            org_id: u64,
            rota_id: u64,
            availability: u64,
        ) -> Result<
            (
                Vec<CareListSlot>,
                Vec<CareListWhitelist>,
                Vec<CareListHoliday>,
                Vec<CareListShift>,
                Vec<UserListAddress>,
                Vec<UserListPersonal>,
                Vec<UserListMeta>,
                Vec<TravelComputeJourneyDto>,
                Vec<GeoListGeo>,
                Vec<CareListWeight>,
            ),
            Box<dyn std::error::Error + Send + Sync>,
        > {
            let same_postcode = |country: [u8; 2], postcode: [u8; 8], geo: &GeoListGeo| {
                geo.country == country && geo.postcode.iter().filter(|byte| **byte != 0).eq(postcode.iter().filter(|byte| **byte != 0 && !byte.is_ascii_whitespace()))
            };
            let mut found_org_links = unsafe { Box::<[std::mem::MaybeUninit<UserListOrgLink>; 1000]>::new_uninit().assume_init() };
            let org_link_count = org_link_db_service
                .filter1000(KIND_USER_LIST_ORG_LINK, |org_link: &UserListOrgLink| org_link.org_id == org_id, &mut found_org_links)
                .await
                .map_err(|error| format!("{error:?}"))?;
            let org_links = found_org_links[..org_link_count].iter().map(|org_link| unsafe { org_link.assume_init_read() }).collect::<Vec<_>>();
            let mut found_shifts = unsafe { Box::<[std::mem::MaybeUninit<CareListSlot>; 1000]>::new_uninit().assume_init() };
            let shift_count = shift_db_service
                .filter1000(
                    KIND_CARE_LIST_SLOT,
                    |shift: &CareListSlot| {
                        org_links.iter().any(|org_link| org_link.b_kind == UserListOrgLink::B_KIND_SHIFT && org_link.b_id == shift.id)
                            && shift.availability != CareListSlot::AVAILABILITY_NOT_AVAILABLE
                            && availability & (1 << shift.availability) != 0
                    },
                    &mut found_shifts,
                )
                .await
                .map_err(|error| format!("{error:?}"))?;
            let shifts = found_shifts[..shift_count].iter().map(|shift| unsafe { shift.assume_init_read() }).collect::<Vec<_>>();
            let mut found_whitelists = unsafe { Box::<[std::mem::MaybeUninit<CareListWhitelist>; 1000]>::new_uninit().assume_init() };
            let whitelist_count = whitelist_db_service
                .filter1000(
                    KIND_CARE_LIST_WHITELIST,
                    |whitelist: &CareListWhitelist| {
                        org_links.iter().any(|org_link| org_link.b_kind == UserListOrgLink::B_KIND_WHITELIST && org_link.b_id == whitelist.id)
                            && (whitelist.b_kind == CareListWhitelist::B_KIND_SHIFT && shifts.iter().any(|shift| shift.id == whitelist.b_id)
                                || whitelist.b_kind == CareListWhitelist::B_KIND_STAFF)
                    },
                    &mut found_whitelists,
                )
                .await
                .map_err(|error| format!("{error:?}"))?;
            let whitelists = found_whitelists[..whitelist_count].iter().map(|whitelist| unsafe { whitelist.assume_init_read() }).collect::<Vec<_>>();
            let mut found_holidays = unsafe { Box::<[std::mem::MaybeUninit<CareListHoliday>; 1000]>::new_uninit().assume_init() };
            let holiday_count = holiday_db_service.limit1000(KIND_CARE_LIST_HOLIDAY, &mut found_holidays).await.map_err(|error| format!("{error:?}"))?;
            let holidays: Vec<CareListHoliday> = found_holidays[..holiday_count]
                .iter()
                .map(|holiday| unsafe { holiday.assume_init_read() })
                .filter(|holiday| {
                    whitelists.iter().any(|whitelist| whitelist.staff_id == holiday.staff_id)
                        && availability & (1 << holiday.availability) != 0
                })
                .collect();
            let mut found_rota_shifts = unsafe { Box::<[std::mem::MaybeUninit<CareListShift>; 1000]>::new_uninit().assume_init() };
            let rota_shift_count = rota_shift_db_service
                .filter1000(
                    KIND_CARE_LIST_SHIFT,
                    |rota_shift: &CareListShift| rota_shift.rota_id == rota_id && shifts.iter().any(|shift| shift.id == rota_shift.slot_id),
                    &mut found_rota_shifts,
                )
                .await
                .map_err(|error| format!("{error:?}"))?;
            let rota_shifts = found_rota_shifts[..rota_shift_count].iter().map(|rota_shift| unsafe { rota_shift.assume_init_read() }).collect::<Vec<_>>();
            let users = whitelists
                .iter()
                .filter(|whitelist| whitelist.b_kind == CareListWhitelist::B_KIND_SHIFT)
                .map(|whitelist| whitelist.staff_id)
                .chain(shifts.iter().map(|shift| shift.user_id))
                .collect::<std::collections::BTreeSet<u64>>();
            let mut found_addresses = unsafe { Box::<[std::mem::MaybeUninit<UserListAddress>; 1000]>::new_uninit().assume_init() };
            let address_count = address_db_service
                .filter1000(KIND_USER_LIST_ADDRESS, |address: &UserListAddress| users.contains(&address.user_id), &mut found_addresses)
                .await
                .map_err(|error| format!("{error:?}"))?;
            let addresses = found_addresses[..address_count].iter().map(|address| unsafe { address.assume_init_read() }).collect::<Vec<_>>();
            let mut found_personals = unsafe { Box::<[std::mem::MaybeUninit<UserListPersonal>; 1000]>::new_uninit().assume_init() };
            let personal_count = personal_db_service
                .filter1000(KIND_USER_LIST_PERSONAL, |personal: &UserListPersonal| users.contains(&personal.user_id), &mut found_personals)
                .await
                .map_err(|error| format!("{error:?}"))?;
            let personals = found_personals[..personal_count].iter().map(|personal| unsafe { personal.assume_init_read() }).collect::<Vec<_>>();
            let mut found_metas = unsafe { Box::<[std::mem::MaybeUninit<UserListMeta>; 1000]>::new_uninit().assume_init() };
            let meta_count = meta_db_service
                .filter1000(KIND_USER_LIST_META, |meta: &UserListMeta| users.contains(&meta.user_id), &mut found_metas)
                .await
                .map_err(|error| format!("{error:?}"))?;
            let metas = found_metas[..meta_count].iter().map(|meta| unsafe { meta.assume_init_read() }).collect::<Vec<_>>();
            let place = |user_id: u64| {
                addresses
                    .iter()
                    .find(|address| address.user_id == user_id && address.postcode[0] != 0)
                    .map(|address| (address.country, address.postcode))
            };
            let postcodes: std::collections::BTreeSet<(([u8; 2], [u8; 8]), ([u8; 2], [u8; 8]))> = whitelists
                .iter()
                .filter(|whitelist| whitelist.b_kind == CareListWhitelist::B_KIND_SHIFT)
                .filter_map(|whitelist| {
                    let from = place(whitelist.staff_id)?;
                    let to = place(shifts.iter().find(|shift| shift.id == whitelist.b_id)?.user_id)?;
                    (from != to).then_some((from, to))
                })
                .chain(
                    whitelists
                        .iter()
                        .filter(|whitelist_a| whitelist_a.b_kind == CareListWhitelist::B_KIND_SHIFT)
                        .flat_map(|whitelist_a| {
                            whitelists
                                .iter()
                                .filter(move |whitelist_b| whitelist_b.b_kind == CareListWhitelist::B_KIND_SHIFT && whitelist_b.staff_id == whitelist_a.staff_id)
                                .map(move |whitelist_b| (whitelist_a, whitelist_b))
                        })
                        .filter_map(|(whitelist_a, whitelist_b)| {
                            let shift_a = shifts.iter().find(|shift| shift.id == whitelist_a.b_id)?;
                            let shift_b = shifts.iter().find(|shift| shift.id == whitelist_b.b_id)?;
                            let from = place(shift_a.user_id)?;
                            let to = place(shift_b.user_id)?;
                            (from != to
                                && shift_a.earliest_start != u16::MAX
                                && shift_a.duration_mins != u16::MAX
                                && shift_b.latest_start != u16::MAX
                                && i64::from(shift_a.earliest_start) + i64::from(shift_a.duration_mins) <= i64::from(shift_b.latest_start))
                            .then_some((from, to))
                        }),
                )
                .collect();
            let mut found_weights = unsafe { Box::<[std::mem::MaybeUninit<CareListWeight>; 1000]>::new_uninit().assume_init() };
            let weight_count = weight_db_service.limit1000(KIND_CARE_LIST_WEIGHT, &mut found_weights).await.map_err(|error| format!("{error:?}"))?;
            let weights = found_weights[..weight_count].iter().map(|weight| unsafe { weight.assume_init_read() }).collect::<Vec<_>>();
            let mut found_geos = unsafe { Box::<[std::mem::MaybeUninit<GeoListGeo>; 1000]>::new_uninit().assume_init() };
            let geo_count = geo_db_service
                .filter1000(
                    KIND_GEO_LIST_GEO,
                    |geo: &GeoListGeo| addresses.iter().any(|address| same_postcode(address.country, address.postcode, geo)),
                    &mut found_geos,
                )
                .await
                .map_err(|error| format!("{error:?}"))?;
            let coords = found_geos[..geo_count].iter().map(|geo| unsafe { geo.assume_init_read() }).collect::<Vec<_>>();
            if let Some(address) = addresses
                .iter()
                .find(|address| address.postcode[0] != 0 && !coords.iter().any(|geo| same_postcode(address.country, address.postcode, geo)))
            {
                return Err(format!("no postcode {} in {}", String::from_utf8_lossy(&address.postcode).trim_end_matches('\0'), String::from_utf8_lossy(&address.country)).into());
            }
            let travels = {
                let coords = &coords;
                futures::future::try_join_all(postcodes.iter().map(|(from, to)| async move {
                    let from = coords
                        .iter()
                        .find(|geo| same_postcode(from.0, from.1, geo))
                        .ok_or_else(|| format!("no coords for postcode {}", String::from_utf8_lossy(&from.1)))?;
                    let to = coords
                        .iter()
                        .find(|geo| same_postcode(to.0, to.1, geo))
                        .ok_or_else(|| format!("no coords for postcode {}", String::from_utf8_lossy(&to.1)))?;
                    let mut travel_compute_journey: TravelComputeJourneyDto = unsafe { std::mem::zeroed() };
                    travel_compute_journey.from_lat = from.lat;
                    travel_compute_journey.from_long = from.long;
                    travel_compute_journey.to_lat = to.lat;
                    travel_compute_journey.to_long = to.long;
                    TravelComputeJourneyDto::handle_compute_journey(motis_url, travel_compute_journey)
                        .await
                        .map_err(Box::<dyn std::error::Error + Send + Sync>::from)
                }))
                .await?
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
            };
            tracing::info!(
                org_links = org_links.len(),
                shifts = shifts.len(),
                whitelists = whitelists.len(),
                holidays = holidays.len(),
                rota_shifts = rota_shifts.len(),
                users = users.len(),
                addresses = addresses.len(),
                personals = personals.len(),
                metas = metas.len(),
                weights = weights.len(),
                postcodes = postcodes.len(),
                coords = coords.len(),
                travels = travels.len()
            );
            Ok((shifts, whitelists, holidays, rota_shifts, addresses, personals, metas, travels, coords, weights))
        }

        pub async fn solver(
            rota_id: u64,
            shifts: &[CareListSlot],
            staffs: &[u64],
            service_users: &[u64],
            whitelists: &[CareListWhitelist],
            holidays: &[CareListHoliday],
            rota_shifts: &[CareListShift],
            addresses: &[UserListAddress],
            personals: &[UserListPersonal],
            metas: &[UserListMeta],
            travels: &[TravelComputeJourneyDto],
            coords: &[GeoListGeo],
            weights: &[CareListWeight],
            weight_solver_max_seconds: i32,
            weight_solver_workers: i32,
        ) -> Result<Vec<CareListShift>, Box<dyn std::error::Error + Send + Sync>> {
            let weight = weights.first().ok_or("weights has no row")?;
            let time = |value: u16| (value != u16::MAX).then(|| i64::from(value));
            let rule = |value: u8| (value != u8::MAX).then(|| i64::from(value));
            let staff_position = |id: u64| staffs.iter().position(|staff| *staff == id).map(|position| position as i64 + 1);
            let shift_position = |id: u64| shifts.iter().position(|shift| shift.id == id).map(|position| position as i64 + 1);
            let point = |lat: f64, long: f64| {
                coords
                    .iter()
                    .position(|geo| geo.lat == lat && geo.long == long)
                    .map(|position| position as i64 + 1)
            };
            let home = |user_id: u64| {
                addresses
                    .iter()
                    .find(|address| address.user_id == user_id && address.postcode[0] != 0)
                    .and_then(|address| {
                        coords.iter().find(|geo| {
                            geo.country == address.country && geo.postcode.iter().filter(|byte| **byte != 0).eq(address.postcode.iter().filter(|byte| **byte != 0 && !byte.is_ascii_whitespace()))
                        })
                    })
                    .and_then(|geo| point(geo.lat, geo.long))
                    .map(Some)
                    .ok_or_else(|| format!("user {user_id} has no postcode in coords"))
            };
            let pinned = |shift: &CareListSlot, nth: usize| {
                rota_shifts
                    .iter()
                    .filter(|rota_shift| rota_shift.slot_id == shift.id && rota_shift.status == CareListShift::STATUS_TRUE)
                    .nth(nth)
                    .map(|rota_shift| staff_position(rota_shift.staff_id).ok_or_else(|| format!("shift {} pins staff {} who is not whitelisted", shift.id, rota_shift.staff_id)))
                    .transpose()
            };
            let whitelisted = whitelists
                .iter()
                .filter(|whitelist| whitelist.b_kind == CareListWhitelist::B_KIND_SHIFT)
                .filter_map(|whitelist| Some((staff_position(whitelist.staff_id)?, shift_position(whitelist.b_id)?, i64::from(whitelist.b_kind) + 1)))
                .chain(
                    whitelists
                        .iter()
                        .filter(|whitelist| whitelist.b_kind == CareListWhitelist::B_KIND_STAFF)
                        .filter_map(|whitelist| Some((staff_position(whitelist.staff_id)?, staff_position(whitelist.b_id)?, i64::from(whitelist.b_kind) + 1))),
                )
                .collect::<Vec<_>>();
            let away = holidays
                .iter()
                .filter_map(|holiday| Some((staff_position(holiday.staff_id)?, i64::from(holiday.availability) + 1, i64::from(holiday.is_on != 0))))
                .collect::<Vec<_>>();
            let routes = travels
                .iter()
                .map(|travel| {
                    Ok((
                        point(travel.from_lat, travel.from_long).ok_or("a travel starts at no postcode in coords")?,
                        point(travel.to_lat, travel.to_long).ok_or("a travel ends at no postcode in coords")?,
                    ))
                })
                .collect::<Result<Vec<_>, &str>>()?;
            let lists = std::collections::BTreeMap::from([
                (
                    "shifts_service_user_id",
                    shifts
                        .iter()
                        .map(|shift| {
                            service_users
                                .iter()
                                .position(|service_user| *service_user == shift.user_id)
                                .map(|position| Some(position as i64 + 1))
                                .ok_or_else(|| format!("shift {} has no service user", shift.id))
                        })
                        .collect::<Result<Vec<_>, String>>()?,
                ),
                ("shifts_availability", shifts.iter().map(|shift| Some(i64::from(shift.availability) + 1)).collect()),
                (
                    "shifts_earliest_start",
                    shifts
                        .iter()
                        .map(|shift| time(shift.earliest_start).map(Some).ok_or_else(|| format!("shift {} has no earliest_start", shift.id)))
                        .collect::<Result<Vec<_>, String>>()?,
                ),
                (
                    "shifts_latest_start",
                    shifts
                        .iter()
                        .map(|shift| time(shift.latest_start).map(Some).ok_or_else(|| format!("shift {} has no latest_start", shift.id)))
                        .collect::<Result<Vec<_>, String>>()?,
                ),
                ("shifts_ideal_start", shifts.iter().map(|shift| time(shift.ideal_start)).collect()),
                ("shifts_permissioned_from", shifts.iter().map(|shift| time(shift.permissioned_from)).collect()),
                ("shifts_permissioned_to", shifts.iter().map(|shift| time(shift.permissioned_to)).collect()),
                (
                    "shifts_duration_mins",
                    shifts
                        .iter()
                        .map(|shift| time(shift.duration_mins).map(Some).ok_or_else(|| format!("shift {} has no duration_mins", shift.id)))
                        .collect::<Result<Vec<_>, String>>()?,
                ),
                (
                    "shifts_max_late_mins",
                    shifts
                        .iter()
                        .map(|shift| rule(shift.max_late_mins).map(Some).ok_or_else(|| format!("shift {} has no max_late_mins", shift.id)))
                        .collect::<Result<Vec<_>, String>>()?,
                ),
                ("shifts_start_time", shifts.iter().map(|shift| time(shift.start_time)).collect()),
                (
                    "shifts_weight",
                    shifts
                        .iter()
                        .map(|shift| rule(shift.weight).map(Some).ok_or_else(|| format!("shift {} has no weight", shift.id)))
                        .collect::<Result<Vec<_>, String>>()?,
                ),
                (
                    "shifts_max_early_leave_min",
                    shifts
                        .iter()
                        .map(|shift| rule(shift.max_early_leave_min).map(Some).ok_or_else(|| format!("shift {} has no max_early_leave_min", shift.id)))
                        .collect::<Result<Vec<_>, String>>()?,
                ),
                (
                    "shifts_staffs_early_leave_count",
                    shifts
                        .iter()
                        .map(|shift| rule(shift.staffs_early_leave_count).map(Some).ok_or_else(|| format!("shift {} has no staffs_early_leave_count", shift.id)))
                        .collect::<Result<Vec<_>, String>>()?,
                ),
                ("shifts_gender", shifts.iter().map(|shift| rule(shift.gender).map(|gender| gender + 1)).collect()),
                ("shifts_staff1_id", shifts.iter().map(|shift| pinned(shift, 0)).collect::<Result<Vec<_>, String>>()?),
                ("shifts_staff2_id", shifts.iter().map(|shift| pinned(shift, 1)).collect::<Result<Vec<_>, String>>()?),
                (
                    "shifts_staffs_required",
                    shifts
                        .iter()
                        .map(|shift| rule(shift.staffs_required).map(Some).ok_or_else(|| format!("shift {} has no staffs_required", shift.id)))
                        .collect::<Result<Vec<_>, String>>()?,
                ),
                ("staffs_postcode", staffs.iter().map(|staff| home(*staff)).collect::<Result<Vec<_>, String>>()?),
                (
                    "staffs_gender",
                    staffs
                        .iter()
                        .map(|staff| personals.iter().find(|personal| personal.user_id == *staff).and_then(|personal| rule(personal.gender)).map(|gender| gender + 1))
                        .collect(),
                ),
                (
                    "staffs_transport",
                    staffs
                        .iter()
                        .map(|staff| {
                            metas
                                .iter()
                                .find(|meta| meta.user_id == *staff)
                                .and_then(|meta| rule(meta.transport))
                                .map(|transport| Some(transport + 1))
                                .ok_or_else(|| format!("staff {staff} has no transport"))
                        })
                        .collect::<Result<Vec<_>, String>>()?,
                ),
                ("staffs_break_mins", staffs.iter().map(|staff| metas.iter().find(|meta| meta.user_id == *staff).and_then(|meta| time(meta.break_mins))).collect()),
                (
                    "staffs_break_required_after_mins",
                    staffs
                        .iter()
                        .map(|staff| metas.iter().find(|meta| meta.user_id == *staff).and_then(|meta| time(meta.break_required_after_mins)))
                        .collect(),
                ),
                (
                    "staffs_availability",
                    staffs
                        .iter()
                        .map(|staff| {
                            metas
                                .iter()
                                .find(|meta| meta.user_id == *staff)
                                .map(|meta| Some(meta.availability as i64))
                                .ok_or_else(|| format!("staff {staff} has no availability"))
                        })
                        .collect::<Result<Vec<_>, String>>()?,
                ),
                ("service_users_postcode", service_users.iter().map(|service_user| home(*service_user)).collect::<Result<Vec<_>, String>>()?),
                (
                    "service_users_distinct_staff_per_day",
                    service_users
                        .iter()
                        .map(|service_user| metas.iter().find(|meta| meta.user_id == *service_user).and_then(|meta| rule(meta.distinct_staff_per_day)))
                        .collect(),
                ),
                (
                    "service_users_staff_call_per_day",
                    service_users
                        .iter()
                        .map(|service_user| metas.iter().find(|meta| meta.user_id == *service_user).and_then(|meta| rule(meta.staff_call_per_day)))
                        .collect(),
                ),
                ("whitelists_staff_id", whitelisted.iter().map(|(staff, _, _)| Some(*staff)).collect()),
                ("whitelists_b_id", whitelisted.iter().map(|(_, b, _)| Some(*b)).collect()),
                ("whitelists_b_kind", whitelisted.iter().map(|(_, _, b_kind)| Some(*b_kind)).collect()),
                ("holidays_staff_id", away.iter().map(|(staff, _, _)| Some(*staff)).collect()),
                ("holidays_availability", away.iter().map(|(_, availability, _)| Some(*availability)).collect()),
                ("holidays_is_on", away.iter().map(|(_, _, is_on)| Some(*is_on)).collect()),
                ("travels_from", routes.iter().map(|(from, _)| Some(*from)).collect()),
                ("travels_to", routes.iter().map(|(_, to)| Some(*to)).collect()),
                ("travels_transport", travels.iter().map(|travel| Some(i64::from(travel.transport) + 1)).collect()),
                ("travels_travel_mins", travels.iter().map(|travel| Some(i64::from(travel.travel_mins))).collect()),
                ("travels_departure_time", travels.iter().map(|travel| travel.departure_time().map(|time| time.rem_euclid(24 * 60 * 60) / 60)).collect()),
            ]);
            let scalars = std::collections::BTreeMap::from([
                ("weight_min_same_client_gap_mins", weight.weight_min_same_client_gap_mins),
                ("weight_penalty_partial_double_up", weight.weight_penalty_partial_double_up),
                ("weight_penalty_per_minute_early_leave", weight.weight_penalty_per_minute_early_leave),
                ("weight_penalty_per_minute_late", weight.weight_penalty_per_minute_late),
                ("weight_penalty_per_minute_permissioned_stretch", weight.weight_penalty_per_minute_permissioned_stretch),
                ("weight_penalty_per_minute_start_moved", weight.weight_penalty_per_minute_start_moved),
                ("weight_penalty_per_minute_travel", weight.weight_penalty_per_minute_travel),
                ("weight_penalty_per_taxi_journey", weight.weight_penalty_per_taxi_journey),
                ("weight_penalty_uncovered_visit", weight.weight_penalty_uncovered_visit),
            ]);
            let model = std::env::temp_dir().join("solve.mzn");
            std::fs::write(&model, include_str!("solve.mzn"))?;
            let data = std::env::temp_dir().join("solve.dzn");
            std::fs::write(
                &data,
                lists
                    .iter()
                    .map(|(name, values)| format!("{name} = [{}];\n", values.iter().map(|value| value.as_ref().map_or("<>".to_string(), i64::to_string)).collect::<Vec<_>>().join(", ")))
                    .chain(scalars.iter().map(|(name, value)| format!("{name} = {value};\n")))
                    .collect::<String>(),
            )?;
            let solved = tokio::process::Command::new("minizinc")
                .args(["--solver", "cp-sat"])
                .arg("--time-limit")
                .arg((i64::from(weight_solver_max_seconds) * 1000).to_string())
                .arg("--parallel")
                .arg(weight_solver_workers.to_string())
                .arg(&model)
                .arg(&data)
                .output()
                .await?;
            if !solved.status.success() {
                return Err(format!(
                    "minizinc exited {}: {}",
                    solved.status,
                    String::from_utf8_lossy(&solved.stderr)
                )
                .into());
            }
            let stdout = String::from_utf8(solved.stdout)?;
            let numbers = stdout
                .rsplit("----------")
                .nth(1)
                .ok_or_else(|| format!("minizinc found no rota: {stdout}"))?
                .split_whitespace()
                .map(str::parse::<i64>)
                .collect::<Result<Vec<_>, _>>()?;
            let penalty = numbers.first().ok_or_else(|| format!("minizinc found no rota: {stdout}"))?;
            tracing::info!(penalty);
            let placements = numbers[1..]
                .chunks_exact(3)
                .map(|placement| Ok((usize::try_from(placement[0])?, usize::try_from(placement[1])?, u32::try_from(placement[2])?)))
                .collect::<Result<Vec<(usize, usize, u32)>, std::num::TryFromIntError>>()?;
            placements
                .iter()
                .map(|(placed, staff, minute)| {
                    let shift = shifts.get(placed - 1).ok_or_else(|| format!("minizinc placed shift {placed} which is not in the list"))?;
                    let staff = staffs.get(staff - 1).ok_or_else(|| format!("minizinc placed staff {staff} who is not in the list"))?;
                    let duration_mins = time(shift.duration_mins).ok_or_else(|| format!("shift {} has no duration_mins", shift.id))?;
                    Ok(match rota_shifts
                        .iter()
                        .find(|rota_shift| rota_shift.slot_id == shift.id && rota_shift.staff_id == *staff && rota_shift.status == CareListShift::STATUS_TRUE)
                    {
                        Some(pinned_rota_shift) => *pinned_rota_shift,
                        None => {
                            let mut rota_shift: CareListShift = unsafe { std::mem::zeroed() };
                            rota_shift.kind = u16::from(KIND_CARE_LIST_SHIFT);
                            rota_shift.rota_id = rota_id;
                            rota_shift.staff_id = *staff;
                            rota_shift.slot_id = shift.id;
                            rota_shift.start_time = minute * 60;
                            rota_shift.end_time = (minute + u32::try_from(duration_mins)?) * 60 % (24 * 60 * 60);
                            rota_shift.status = CareListShift::STATUS_FALSE;
                            rota_shift
                        }
                    })
                })
                .collect()
        }
    }
    
    pub mod serve {

        use axum::extract::Request;
        use axum::middleware::Next;
        use axum::response::Response;
        use std::sync::OnceLock;
        use std::time::Instant;
        use axum::http::{HeaderName, HeaderValue};
        use axum::Router;
        use tokio::io::AsyncBufReadExt;
        use tower_http::services::{ServeDir, ServeFile};
        use tower_http::set_header::SetResponseHeaderLayer;
        use axum::body::Body;
        use axum::extract::{DefaultBodyLimit, OriginalUri};
        use axum::http::header::{CONNECTION, CONTENT_LENGTH, HOST, TRANSFER_ENCODING};
        use axum::http::StatusCode;
        use axum::response::Redirect;
        use axum::routing::{get, post};
        use tower_http::cors::{Any, CorsLayer};
        use owo_colors::{AnsiColors, OwoColorize};
        use rustls::pki_types::pem::PemObject;
        use rustls::pki_types::{CertificateDer, PrivateKeyDer};
        use tower::ServiceExt;

        pub struct Service {
            pub host: Option<String>,
            pub run: Option<String>,
            pub path: Option<String>,
            pub addr: Option<String>,
            pub ssldir: Option<std::path::PathBuf>,
            pub color: Option<String>,
            pub strip_prefix: bool,
        }

        pub async fn command(
            database: crate::file::FileDbService,
            motis_url: &str,
            ui_database_url: &str,
            localisation_database_url: &str,
            geo_database_url: &str,
            user_url: &str,
            web_dir: &std::path::Path,
            media_dir: &std::path::Path,
            wp_dir: &std::path::Path,
            php_fpm: &str,
            pg_dir: &std::path::Path,
            frpc_dir: &std::path::Path,
            weight_solver_max_seconds: i32,
            weight_solver_workers: i32,
        ) -> Result<(), Box<dyn std::error::Error>> {
            let services = vec![
                Service {
                    host: Some("springcarerecruitment.com".to_string()),
                    run: Some("cd $HOME/htmlapps/springcarerecruitment.com && npm start".to_string()),
                    path: None,
                    addr: Some("http://localhost:9001".to_string()),
                    ssldir: Some(std::path::PathBuf::from("/Users/u/sslapps/femi/")),
                    color: Some("bright magenta".to_string()),
                    strip_prefix: false,
                },
                Service {
                    host: Some("femi.market".to_string()),
                    run: None,
                    path: None,
                    addr: None,
                    ssldir: Some(std::path::PathBuf::from("/Users/u/sslapps/femi/")),
                    color: None,
                    strip_prefix: false,
                },
                Service {
                    host: Some("timesheet".to_string()),
                    run: Some(r#"cd $HOME/jsapps/timesheet && (grep -q trailingSlash next.config.mjs || ((grep -q basePath next.config.mjs || sed -i "" "s|const nextConfig = {|const nextConfig = { basePath: \"/timesheet\",|" next.config.mjs) && sed -i "" "s|basePath: \"/timesheet\",|basePath: \"/timesheet\", trailingSlash: true,|" next.config.mjs && npm run build)) && npm start -- --port 9008 -H 0.0.0.0"#.to_string()),
                    path: Some("/timesheet".to_string()),
                    addr: Some("http://localhost:9008".to_string()),
                    ssldir: None,
                    color: None,
                    strip_prefix: false,
                },
            ];
            let width = services.iter().filter_map(|service| service.host.as_deref()).map(str::len).max().ok_or("no SERVICE_ variable set")?;
            let provider = rustls::crypto::ring::default_provider();
            let mut resolver = rustls::server::ResolvesServerCertUsingSni::new();
            for service in &services {
                let (Some(host), Some(dir)) = (&service.host, &service.ssldir) else { continue };
                for served in [host.clone(), format!("www.{host}")] {
                    let cert_file = dir.join(format!("{served}.crt"));
                    let key_file = dir.join(format!("{served}.key"));
                    let chain = CertificateDer::pem_file_iter(&cert_file)
                        .map_err(|error| format!("{}: {error}", cert_file.display()))?
                        .collect::<Result<Vec<_>, _>>()
                        .map_err(|error| format!("{}: {error}", cert_file.display()))?;
                    let key = PrivateKeyDer::from_pem_file(&key_file).map_err(|error| format!("{}: {error}", key_file.display()))?;
                    resolver
                        .add(&served, rustls::sign::CertifiedKey::from_der(chain, key, &provider)?)
                        .map_err(|error| format!("{served}: {error}"))?;
                    tracing::info!("{served} certificate from {}", cert_file.display());
                }
            }
            let childs = services
                .iter()
                .filter_map(|service| match (&service.host, &service.run) {
                    (Some(host), Some(run)) => Some((host, run, &service.color)),
                    _ => None,
                })
                .map(|(host, run, color)| {
                    let colour = match color {
                        Some(color) => color
                            .parse::<owo_colors::DynColors>()
                            .map_err(|_| format!("{host}: color `{color}` is not one owo-colors knows"))?,
                        None => owo_colors::DynColors::Ansi(
                            [AnsiColors::BrightRed, AnsiColors::BrightGreen, AnsiColors::BrightYellow, AnsiColors::BrightBlue, AnsiColors::BrightMagenta, AnsiColors::BrightCyan]
                                [host.bytes().map(usize::from).sum::<usize>() % 6],
                        ),
                    };
                    let mut child = tokio::process::Command::new("sh")
                        .args(["-c", run])
                        .process_group(0)
                        .stdout(std::process::Stdio::piped())
                        .stderr(std::process::Stdio::piped())
                        .kill_on_drop(true)
                        .spawn()
                        .map_err(|error| format!("{host}: {error}"))?;
                    let prefix = format!("{host:width$} |");
                    let stdout = child.stdout.take().ok_or(format!("{host}: no stdout"))?;
                    let out = prefix.clone();
                    tokio::spawn(async move {
                        let mut lines = tokio::io::BufReader::new(stdout).lines();
                        while let Ok(Some(line)) = lines.next_line().await {
                            println!("{} {line}", out.color(colour));
                        }
                    });
                    let stderr = child.stderr.take().ok_or(format!("{host}: no stderr"))?;
                    tokio::spawn(async move {
                        let mut lines = tokio::io::BufReader::new(stderr).lines();
                        while let Ok(Some(line)) = lines.next_line().await {
                            println!("{} {line}", prefix.color(colour));
                        }
                    });
                    tracing::info!("{host} started `{run}`, pid {:?}", child.id());
                    Ok::<_, Box<dyn std::error::Error>>(child)
                })
                .collect::<Result<Vec<_>, _>>()?;
            let mut config = rustls::ServerConfig::builder_with_provider(std::sync::Arc::new(provider))
                .with_safe_default_protocol_versions()?
                .with_no_client_auth()
                .with_cert_resolver(std::sync::Arc::new(resolver));
            config.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];
            let tls = axum_server::tls_rustls::RustlsConfig::from_config(std::sync::Arc::new(config));

            let mut phpfm = phpfm(wp_dir)?;
            let mut frpc = frpc(frpc_dir)?;
            let client = reqwest::Client::new();

            let apps = Router::new()
                .nest(
                    "/api/care",
                    Router::new()
                        .merge(crate::care::list_doc::route::route())
                        .merge(crate::care::list_shift::route::route())
                        .merge(crate::care::list_holiday::route::route())
                        .merge(crate::care::list_nearby_shift::route::route())
                        .merge(crate::care::list_rota::route::route())
                        .merge(crate::care::list_slot::route::route())
                        .merge(crate::care::list_weight::route::route())
                        .merge(crate::care::list_whitelist::route::route())
                        .merge(crate::care::solve_rota::route::route()),
                )
                .nest("/api/user", Router::new().merge(crate::user::route::route()))
                .nest("/api/chat", Router::new().merge(crate::chat::route::route()))
                .nest("/api/travel", Router::new().merge(crate::travel::compute_journey::route::route()))
                .nest("/api/geo", Router::new().merge(crate::geo::route::route()))
                .nest(
                    "/api/music",
                    Router::new()
                        .merge(crate::music::upload_song::route::route())
                        .merge(crate::music::upload_image::route::route())
                        .merge(crate::music::extract_genre::route::route())
                        .merge(crate::music::extract_image::route::route())
                        .merge(crate::music::extract_lyrics::route::route())
                        .merge(crate::music::list_asset::route::route())
                        .merge(crate::music::list_asset_link::route::route())
                        .merge(crate::music::list_line::route::route())
                        .merge(crate::music::list_lyrics::route::route())
                )
                .layer(DefaultBodyLimit::max((1024 * 1024) * 30))
                .layer(
                    CorsLayer::new()
                        .allow_origin(Any)
                        .allow_methods(Any)
                        .allow_headers(Any),
                )
                .layer(axum::middleware::from_fn(log_requests))
                .with_state(crate::commands::serve::AppState {
                    database: std::sync::Arc::new(database),
                    geo_database_url: geo_database_url.to_string(),
                    motis_url: motis_url.to_string(),
                    fs_url: media_dir.to_string_lossy().into_owned(),
                    weight_solver_max_seconds,
                    weight_solver_workers,
                });

            let root = Router::new()
                .merge(apps)
                // .nest("/api/ui", ui_service::commands::serve::start_server(ui_database_url).await?)
                // .nest("/api/localisation", localisation_service::commands::serve::start_server(localisation_database_url).await?)
                .route("/blog", get(|| async { Redirect::temporary("/blog/") }))
                .nest("/blog/", wordpress_service::commands::serve::start_server(wp_dir, php_fpm).await?)
                .merge(web(web_dir, media_dir).await?);

            let root = services.iter().fold(root, |root, service| {
                let (Some(path), Some(addr)) = (&service.path, &service.addr) else { return root };
                let proxy = client.clone();
                let slash = format!("{path}/");
                let target = slash.clone();
                let addr = addr.clone();
                let strip_prefix = service.strip_prefix;
                root.route(path, get(move || async move { Redirect::temporary(&target) }))
                    .nest(&slash, Router::new().fallback(move |request| forward(proxy.clone(), addr.clone(), strip_prefix, request)))
            });

            let services = std::sync::Arc::new(services);
            let router = Router::new().fallback(move |request: Request| {
                let root = root.clone();
                let client = client.clone();
                let services = services.clone();
                async move {
                    let host = match request.uri().authority() {
                        Some(authority) => authority.host().to_string(),
                        None => request
                            .headers()
                            .get(HOST)
                            .ok_or(StatusCode::BAD_REQUEST)?
                            .to_str()
                            .map_err(|_| StatusCode::BAD_REQUEST)?
                            .split(':')
                            .next()
                            .ok_or(StatusCode::BAD_REQUEST)?
                            .to_string(),
                    };
                    match services.iter().find(|service| service.host.as_deref() == Some(host.as_str()) || service.host.as_deref() == host.strip_prefix("www.")) {
                        Some(Service { addr: Some(addr), path: None, .. }) => forward(client, addr.clone(), false, request).await,
                        _ => {
                            let Ok(response) = root.oneshot(request).await;
                            Ok(response)
                        }
                    }
                }
            });

            tokio::spawn(
                axum_server::bind("0.0.0.0:80".parse::<std::net::SocketAddr>()?).serve(
                    Router::new()
                        .fallback(|request: Request| async move {
                            let host = request.headers().get(HOST).ok_or(StatusCode::BAD_REQUEST)?.to_str().map_err(|_| StatusCode::BAD_REQUEST)?;
                            Ok::<_, StatusCode>(Redirect::permanent(&format!("https://{host}{}", request.uri())))
                        })
                        .into_make_service(),
                ),
            );

            let mut terminate = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())?;
            tokio::select! {
                served = axum_server::bind_rustls("0.0.0.0:443".parse::<std::net::SocketAddr>()?, tls).serve(router.into_make_service_with_connect_info::<std::net::SocketAddr>()) => served?,
                interrupted = tokio::signal::ctrl_c() => interrupted?,
                _ = terminate.recv() => {}
            }

            tracing::info!("interrupting php-fpm, frpc and every service");
            for pid in [phpfm.id(), frpc.id()].into_iter().flatten() {
                unsafe { libc::kill(pid as libc::pid_t, libc::SIGINT) };
            }
            for pid in childs.iter().filter_map(|child| child.id()) {
                unsafe { libc::kill(-(pid as libc::pid_t), libc::SIGINT) };
            }
            let stopped = async {
                phpfm.wait().await?;
                frpc.wait().await?;
                for mut child in childs {
                    child.wait().await?;
                }
                Ok::<_, std::io::Error>(())
            };
            if tokio::time::timeout(std::time::Duration::from_secs(5), stopped).await.is_err() {
                tracing::warn!("a child is still running after 5 s, killing");
            }
            Ok(())
        }

        async fn forward(client: reqwest::Client, upstream: String, strip_prefix: bool, request: Request) -> Result<Response, StatusCode> {
            let path = match strip_prefix {
                true => request.uri().path_and_query(),
                false => request.extensions().get::<OriginalUri>().and_then(|uri| uri.path_and_query()),
            }
            .map(|path| path.as_str().to_string())
            .ok_or(StatusCode::BAD_REQUEST)?;
            let (parts, body) = request.into_parts();
            let mut upstream_request = client.request(parts.method, format!("{upstream}{path}"));
            for (name, value) in &parts.headers {
                if name != HOST && name != CONTENT_LENGTH && name != TRANSFER_ENCODING && name != CONNECTION {
                    upstream_request = upstream_request.header(name, value);
                }
            }
            let upstream_response = upstream_request
                .body(reqwest::Body::wrap_stream(body.into_data_stream()))
                .send()
                .await
                .map_err(|_| StatusCode::BAD_GATEWAY)?;
            let mut response = Response::builder().status(upstream_response.status());
            for (name, value) in upstream_response.headers() {
                if name != TRANSFER_ENCODING && name != CONNECTION {
                    response = response.header(name, value);
                }
            }
            response.body(Body::from_stream(upstream_response.bytes_stream())).map_err(|_| StatusCode::BAD_GATEWAY)
        }

        async fn log_requests(request: Request, next: Next) -> Response {
            let method = request.method().clone();
            let uri = request.uri().clone();
            let ip = match request.headers().get("x-forwarded-for").map(|value| value.to_str()) {
                Some(Ok(forwarded)) => match forwarded.split(',').next() {
                    Some(first) => first.trim().to_string(),
                    None => "?".to_string(),
                },
                _ => "?".to_string(),
            };
            let host = match request
                .headers()
                .get("x-forwarded-host")
                .or_else(|| request.headers().get(axum::http::header::HOST))
                .map(|value| value.to_str())
            {
                Some(Ok(forwarded)) => match forwarded.split(':').next() {
                    Some(first) => first.trim().to_string(),
                    None => "?".to_string(),
                },
                _ => "?".to_string(),
            };

            let start = Instant::now();
            let response = next.run(request).await;
            let duration_ms = start.elapsed().as_millis();
            let status = response.status();

            match status.is_client_error() || status.is_server_error() {
                true => {
                    let (parts, body) = response.into_parts();
                    let bytes = match axum::body::to_bytes(body, usize::MAX).await {
                        Ok(bytes) => bytes,
                        Err(_) => axum::body::Bytes::new(),
                    };
                    let error = String::from_utf8_lossy(&bytes);
                    match status.is_server_error() {
                        true => tracing::event!(
                            tracing::Level::ERROR,
                            path = %uri, host = %host, method = %method,
                            status = status.as_u16(), duration_ms, ip = %ip,
                            error = %error,
                        ),
                        false => tracing::event!(
                            tracing::Level::WARN,
                            path = %uri, host = %host, method = %method,
                            status = status.as_u16(), duration_ms, ip = %ip,
                            error = %error,
                        ),
                    }
                    Response::from_parts(parts, axum::body::Body::from(bytes))
                }
                false => {
                    tracing::event!(
                        tracing::Level::INFO,
                        path = %uri, host = %host, method = %method,
                        status = status.as_u16(), duration_ms, ip = %ip,
                    );
                    response
                }
            }
        }

        pub fn frpc(dir: &std::path::Path) -> Result<tokio::process::Child, Box<dyn std::error::Error>> {
            let mut frpc = tokio::process::Command::new("frpc")
                .args(["-c", "femi.toml"])
                .current_dir(dir)
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .kill_on_drop(true)
                .spawn()
                .map_err(|error| format!("frpc: {error}"))?;
            let stdout = frpc.stdout.take().ok_or("frpc: no stdout")?;
            tokio::spawn(async move {
                let mut lines = tokio::io::BufReader::new(stdout).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    println!("{} {line}", "frpc     |".white());
                }
            });
            let stderr = frpc.stderr.take().ok_or("frpc: no stderr")?;
            tokio::spawn(async move {
                let mut lines = tokio::io::BufReader::new(stderr).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    println!("{} {line}", "frpc     |".white());
                }
            });
            Ok(frpc)
        }

        pub fn phpfm(wordpress: &std::path::Path) -> Result<tokio::process::Child, Box<dyn std::error::Error>> {
            let mut phpfm = tokio::process::Command::new("/opt/homebrew/opt/php/sbin/php-fpm")
                .arg("-F")
                .current_dir(wordpress)
                .stderr(std::process::Stdio::piped())
                .kill_on_drop(true)
                .spawn()
                .map_err(|error| format!("php-fpm: {error}"))?;
            let stderr = phpfm.stderr.take().ok_or("php-fpm: no stderr")?;
            tokio::spawn(async move {
                let mut lines = tokio::io::BufReader::new(stderr).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    println!("{} {line}", "php-fpm  |".blue());
                }
            });
            Ok(phpfm)
        }

        pub fn spring(dir: &std::path::Path) -> Result<tokio::process::Child, Box<dyn std::error::Error>> {
            let mut spring = tokio::process::Command::new("npm")
                .args(["start"])
                .current_dir(dir)
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .kill_on_drop(true)
                .spawn()
                .map_err(|error| format!("spring: {error}"))?;
            let stdout = spring.stdout.take().ok_or("spring: no stdout")?;
            tokio::spawn(async move {
                let mut lines = tokio::io::BufReader::new(stdout).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    println!("{} {line}", "spring   |".bright_magenta());
                }
            });
            let stderr = spring.stderr.take().ok_or("spring: no stderr")?;
            tokio::spawn(async move {
                let mut lines = tokio::io::BufReader::new(stderr).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    println!("{} {line}", "spring   |".bright_magenta());
                }
            });
            Ok(spring)
        }

        pub async fn web(web_dir: &std::path::Path, media_dir: &std::path::Path) -> Result<Router, Box<dyn std::error::Error>> {
            let metadata = tokio::fs::metadata(web_dir).await.map_err(|error| format!("{}: {error}", web_dir.display()))?;
            if !metadata.is_dir() {
                return Err(format!("{}: not a directory", web_dir.display()).into());
            }
            let metadata = tokio::fs::metadata(media_dir).await.map_err(|error| format!("{}: {error}", media_dir.display()))?;
            if !metadata.is_dir() {
                return Err(format!("{}: not a directory", media_dir.display()).into());
            }
            Ok(Router::new()
                .fallback_service(ServeDir::new(web_dir).fallback(ServeDir::new(media_dir).fallback(ServeFile::new(web_dir.join("index.html")))))
                .layer(SetResponseHeaderLayer::overriding(
                    HeaderName::from_static("document-isolation-policy"),
                    HeaderValue::from_static("isolate-and-credentialless"),
                )))
        }


        #[derive(Clone)]
        pub struct AppState {
            pub database: std::sync::Arc<super::super::file::FileDbService>,
            pub geo_database_url: String,
            pub motis_url: String,
            pub fs_url: String,
            pub weight_solver_max_seconds: i32,
            pub weight_solver_workers: i32,
        }


        pub static ALIBABA_STUDIO_API_LOCK: OnceLock<String> = OnceLock::new();
        pub static ALIBABA_STUDIO_BASE_LOCK: OnceLock<String> = OnceLock::new();
        pub static FAL_KEY_LOCK: OnceLock<String> = OnceLock::new();
        pub static COMFY_KEY_LOCK: OnceLock<String> = OnceLock::new();
        pub static NGROK_AI_LOCK: OnceLock<String> = OnceLock::new();
        pub static NGROK_AI_URL_LOCK: OnceLock<String> = OnceLock::new();
        pub static QWEN_ASR_0_6B_DIR_LOCK: OnceLock<String> = OnceLock::new();

        pub static COMFY_FLUX2_KLEIN_I2I_WORKFLOW_LOCK: OnceLock<String> = OnceLock::new();
        pub static COMFY_FLUX2_DEV_I2I_WORKFLOW_LOCK: OnceLock<String> = OnceLock::new();
        pub static COMFY_LTX2_3A2V_WORKFLOW_LOCK: OnceLock<String> = OnceLock::new();
        pub static SSLPUB_LOCK: OnceLock<String> = OnceLock::new();
        pub static SSLPRIV_LOCK: OnceLock<String> = OnceLock::new();
    }

    pub mod init_geo {
        use super::super::db_service::DbService;
        use super::super::geo::GeoListGeo;
        use super::super::id_service::IdService;
        use super::super::super::kind::KIND_GEO_LIST_GEO;

        pub async fn command(
            db_service: &(impl DbService + IdService),
            files: &[std::path::PathBuf],
            postcode: &str,
            lat: &str,
            long: &str,
            country: [u8; 2],
        ) -> Result<(), Box<dyn std::error::Error>> {
            let mut written = 0;
            let mut skipped = 0;
            for file in files {
                let mut reader = csv::Reader::from_path(file)?;
                let headers = reader.headers()?.clone();
                let postcode_index = headers.iter().position(|header| header == postcode).ok_or(format!("{}: no field {postcode}", file.display()))?;
                let lat_index = headers.iter().position(|header| header == lat).ok_or(format!("{}: no field {lat}", file.display()))?;
                let long_index = headers.iter().position(|header| header == long).ok_or(format!("{}: no field {long}", file.display()))?;
                for record in reader.records() {
                    let record = record?;
                    let latitude: f64 = record[lat_index].parse().map_err(|error| format!("{}: {lat} {:?}: {error}", file.display(), &record[lat_index]))?;
                    let longitude: f64 = record[long_index].parse().map_err(|error| format!("{}: {long} {:?}: {error}", file.display(), &record[long_index]))?;
                    if !(-90.0..=90.0).contains(&latitude) || !(-180.0..=180.0).contains(&longitude) {
                        skipped += 1;
                        continue;
                    }
                    let key = record[postcode_index].chars().filter(|character| !character.is_whitespace()).collect::<String>();
                    let mut postcode_bytes = [0u8; 10];
                    postcode_bytes
                        .get_mut(..key.len())
                        .ok_or(format!("{}: {postcode} {key:?} is longer than 10 bytes", file.display()))?
                        .copy_from_slice(key.as_bytes());
                    let next_id = db_service.next_id().await;
                    let mut geo: GeoListGeo = unsafe { std::mem::zeroed() };
                    geo.id = next_id.id();
                    geo.kind = u16::from(KIND_GEO_LIST_GEO);
                    geo.lat = latitude;
                    geo.long = longitude;
                    geo.country = country;
                    geo.postcode = postcode_bytes;
                    db_service.create_with_id(unsafe { std::slice::from_raw_parts((&geo as *const GeoListGeo) as *const u8, std::mem::size_of::<GeoListGeo>()) }).await.map_err(|error| format!("{}: {error:?}", file.display()))?;
                    next_id.commit();
                    written += 1;
                }
            }
            println!("{written} postcodes written, {skipped} rows without a coordinate skipped");
            Ok(())
        }

    }

    pub mod build_web {
        pub async fn command(root_dir: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
            let status = tokio::process::Command::new(root_dir.join("gradlew"))
                .current_dir(root_dir)
                .args([":app:webApp:wasmJsBrowserDistribution"])
                .status()
                .await?;
            status
                .success()
                .then_some(())
                .ok_or_else(|| format!("gradlew wasmJsBrowserDistribution: {status}"))?;
            Ok(())
        }
    }
}

