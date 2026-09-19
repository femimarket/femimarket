#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
pub struct Whitelist {
    pub id: i64,
    pub staff_id: i64,
    pub shift_id: i64,
    pub reason: String,
    pub created_by: i64,
    pub updated_by: i64,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}
