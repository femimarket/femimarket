use mysql_async::prelude::*;
use mysql_async::{params, Pool};

use crate::posts::Post;

pub(crate) async fn user_id(pool: &Pool, user_id: &str) -> Result<Vec<Post>, mysql_async::Error> {
    let mut conn = pool.get_conn().await?;
    conn.exec(include_str!("user_id.sql"), params! { "user_id" => user_id }).await
}
