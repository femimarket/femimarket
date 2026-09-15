use mysql_async::prelude::*;
use mysql_async::{params, Pool};

use crate::users::User;

pub async fn matrix_id(pool: &Pool, matrix_id: &str) -> Result<Option<User>, mysql_async::Error> {
    let mut conn = pool.get_conn().await?;
    conn.exec_first(include_str!("matrix_id.sql"), params! { "matrix_id" => matrix_id }).await
}
