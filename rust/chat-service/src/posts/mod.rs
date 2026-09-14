use mysql_async::prelude::FromRow;

#[derive(Clone, Debug, PartialEq, Eq, FromRow, serde::Serialize, serde::Deserialize)]
#[mysql(crate_name = "mysql_async", table_name = "posts")]
pub struct Post {
    pub id: String,
    pub room_id: String,
    pub thread_id: String,
    pub parent_thread_id: String,
    pub created_at: chrono::NaiveDateTime,
    pub updated_at: chrono::NaiveDateTime,
}
