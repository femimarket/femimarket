use mysql_async::prelude::FromRow;

#[derive(Clone, Debug, PartialEq, FromRow, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
#[mysql(crate_name = "mysql_async", table_name = "weights")]
pub struct Weight {
    pub id: String,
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
    pub reason: String,
    pub created_by: String,
    pub updated_by: String,
    pub created_at: chrono::NaiveDateTime,
    pub updated_at: chrono::NaiveDateTime,
}
