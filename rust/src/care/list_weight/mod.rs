pub mod handle;
pub mod route;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CareListWeight {
    pub id: u64,
    pub kind: u8,
    pub weight_min_same_client_gap_mins: i32,
    pub weight_penalty_non_preferred_worker: i32,
    pub weight_penalty_partial_double_up: i32,
    pub weight_penalty_per_minute_early_leave: i32,
    pub weight_penalty_per_minute_late: i32,
    pub weight_penalty_per_minute_permissioned_stretch: i32,
    pub weight_penalty_per_minute_start_moved: i32,
    pub weight_penalty_per_minute_travel: i32,
    pub weight_penalty_per_taxi_journey: i32,
    pub weight_penalty_uncovered_high_priority_multiplier: f64,
    pub weight_penalty_uncovered_visit: i32,
    pub weight_solver_max_seconds: i32,
    pub weight_solver_workers: i32,
    pub reason: [u8; 32],
    pub created_by: u64,
    pub updated_by: u64,
    pub created_at: i64,
    pub updated_at: i64,
}

pub const KIND_CARE_LIST_WEIGHT: u8 = 11;
