use mysql_async::prelude::*;
use mysql_async::{params, Pool};

use crate::threads::Thread;

pub async fn post_id(pool: &Pool, post_id: &str) -> Result<Option<Thread>, mysql_async::Error> {
    let mut conn = pool.get_conn().await?;
    conn.exec_first(include_str!("post_id.sql"), params! { "post_id" => post_id }).await
}
