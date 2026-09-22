//! One row per solve run: the date it solved, how long it took, and the
//! note - which records how the run ended (optimal, timed-out draft,
//! infeasible) and anything else worth saying about it - the frame around
//! a set of assignments.

pub mod assign_shifts;
pub mod create;
pub mod route;
pub mod solve;

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
pub struct Rota {
    pub id: i64,
    /// Wall-clock seconds the solve took.
    pub wall_seconds: Option<f64>,
    pub note: String,
    /// Who asserted this fact, and when.
    pub user_id: i64,
    pub created_at: chrono::DateTime<chrono::Utc>,
}
