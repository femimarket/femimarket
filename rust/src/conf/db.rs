pub mod care {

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
    use crate::commands::serve::AppState;
    use crate::db_service::DbService;
    use crate::id_service::IdService;
    use crate::music::list_asset::KIND_MUSIC_LIST_ASSET;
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
            let user_list_id = crate::user::middleware::require(state.database.as_ref(), bearer.token(), &span, crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT, "only management may create assets").await?;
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
                    let bytes = unsafe { std::slice::from_raw_parts(&asset as *const MusicListAsset as *const u8, std::mem::size_of::<MusicListAsset>()) };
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
                        std::mem::size_of::<MusicListAsset>(),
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
}
