use mysql_async::prelude::*;
use mysql_async::{params, Pool};

use crate::threads::Thread;

pub async fn event_id(pool: &Pool, event_id: &str) -> Result<Option<Thread>, mysql_async::Error> {
    let mut conn = pool.get_conn().await?;
    conn.exec_first(include_str!("event_id.sql"), params! { "event_id" => event_id }).await
}
