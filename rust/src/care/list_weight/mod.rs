pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct CareListWeight {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    pub weight_penalty_uncovered_high_priority_multiplier: f64,
    pub weight_min_same_client_gap_mins: i32,
    pub weight_penalty_non_preferred_worker: i32,
    pub weight_penalty_partial_double_up: i32,
    pub weight_penalty_per_minute_early_leave: i32,
    pub weight_penalty_per_minute_late: i32,
    pub weight_penalty_per_minute_permissioned_stretch: i32,
    pub weight_penalty_per_minute_start_moved: i32,
    pub weight_penalty_per_minute_travel: i32,
    pub weight_penalty_per_taxi_journey: i32,
    pub weight_penalty_uncovered_visit: i32,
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
    pub fn patch_list_weight_weight_penalty_uncovered_high_priority_multiplier(
        &mut self,
    ) {}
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
pub const KIND_CARE_LIST_WEIGHT: u8 = 11;
