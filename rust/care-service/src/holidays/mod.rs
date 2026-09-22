use user_service::users::Availability;

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
pub struct Holiday {
    pub id: i64,
    pub staff_id: i64,
    pub availability: Availability,
    pub is_on: bool,
    pub reason: String,
    pub created_by: i64,
    pub updated_by: i64,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}
