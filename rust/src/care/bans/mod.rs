#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
pub struct Ban {
    pub id: i64,
    pub staff1_id: i64,
    pub staff2_id: i64,
    pub reason: String,
    pub created_by: i64,
    pub updated_by: i64,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub updated_at: chrono::DateTime<chrono::Utc>,
}


