use mysql_async::prelude::FromRow;

use crate::users::Availability;

#[derive(Clone, Debug, PartialEq, Eq, FromRow, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
#[mysql(crate_name = "mysql_async", table_name = "whitelists")]
pub struct Whitelist {
    pub id: i32,
    pub carer_id: String,
    pub service_user_id: String,
    pub availability: Availability,
    pub reason: String,
    pub created_by: String,
    pub updated_by: String,
    pub created_at: chrono::NaiveDateTime,
    pub updated_at: chrono::NaiveDateTime,
}
