use mysql_async::prelude::*;
use mysql_async::{params, Pool};

use crate::users::User;

pub(crate) async fn candidates(pool: &Pool, user_id: &str) -> Result<Vec<User>, mysql_async::Error> {
    let mut conn = pool.get_conn().await?;
    conn.exec(include_str!("candidates.sql"), params! { "user_id" => user_id }).await
}
