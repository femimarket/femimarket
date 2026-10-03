#[derive(Debug)]
pub struct Weight {
    /// The least minutes between two visits to the same service user.
    pub weight_min_same_client_gap_mins: i32,
    /// The price of a visit for two that gets only one carer.
    pub weight_penalty_partial_double_up: i32,
    /// The price of each minute a carer leaves early.
    pub weight_penalty_per_minute_early_leave: i32,
    /// The price of each minute a carer arrives late.
    pub weight_penalty_per_minute_late: i32,
    /// The price of each minute a visit starts outside its earliest and latest start.
    pub weight_penalty_per_minute_permissioned_stretch: i32,
    /// The price of each minute a visit starts away from its ideal start.
    pub weight_penalty_per_minute_start_moved: i32,
    /// The price of each minute of travel.
    pub weight_penalty_per_minute_travel: i32,
    /// The price of one taxi journey.
    pub weight_penalty_per_taxi_journey: i32,
    /// The price of one empty seat on a visit, times the visit's weight.
    pub weight_penalty_uncovered_visit: i32,
}

pub const WEIGHT: Weight = Weight {
    /// 3 hours
    weight_min_same_client_gap_mins: 180,
    /// 150,000
    weight_penalty_partial_double_up: 150_000,
    /// 300 a minute
    weight_penalty_per_minute_early_leave: 300,
    /// 200 a minute
    weight_penalty_per_minute_late: 200,
    /// 500 a minute
    weight_penalty_per_minute_permissioned_stretch: 500,
    /// 20 a minute
    weight_penalty_per_minute_start_moved: 20,
    /// 5 a minute
    weight_penalty_per_minute_travel: 5,
    /// 150,000
    weight_penalty_per_taxi_journey: 150_000,
    /// 500,000
    weight_penalty_uncovered_visit: 500_000,
};
