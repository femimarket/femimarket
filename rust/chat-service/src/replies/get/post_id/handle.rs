use mysql_async::prelude::*;
use mysql_async::{params, Pool};

use crate::replies::Reply;

pub(crate) async fn post_id(pool: &Pool, post_id: &str) -> Result<Vec<Reply>, mysql_async::Error> {
    let mut conn = pool.get_conn().await?;
    conn.exec(include_str!("post_id.sql"), params! { "post_id" => post_id }).await
}
