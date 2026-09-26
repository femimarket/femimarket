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

pub const KIND_CARE_LIST_WEIGHT: u8 = 11;
