use mysql_async::prelude::*;
use mysql_async::{params, Pool};

use crate::shifts::Shift;

pub(crate) async fn service_user(pool: &Pool, id: &str) -> Result<Vec<Shift>, mysql_async::Error> {
    let mut conn = pool.get_conn().await?;
    conn.exec(include_str!("service_user.sql"), params! { "id" => id }).await
}
