use mysql_async::prelude::FromRow;

#[derive(Clone, Debug, PartialEq, Eq, FromRow, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
#[mysql(crate_name = "mysql_async", table_name = "holidays")]
pub struct Holiday {
    pub id: i32,
    pub staff_id: i32,
    pub from_date: chrono::NaiveDate,
    pub to_date: chrono::NaiveDate,
    pub start_time: chrono::NaiveTime,
    pub end_time: chrono::NaiveTime,
    pub note: String,
    /// Who asserted this fact, and when.
    pub user_id: String,
    pub created_at: chrono::NaiveDateTime,
    /// Why it was terminated early; null = ran its course. Settable once.
    pub updated_note: Option<String>,
    pub updated_at: Option<chrono::NaiveDateTime>,
    pub approved_note: Option<String>,
    pub approved: Option<chrono::NaiveDateTime>,
}
