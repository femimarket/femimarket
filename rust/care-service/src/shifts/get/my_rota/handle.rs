use mysql_async::prelude::*;
use mysql_async::{params, Pool};

use crate::shifts::Shift;

pub(crate) async fn my_rota(pool: &Pool, user_id: &str) -> Result<Vec<Shift>, mysql_async::Error> {
    let mut conn = pool.get_conn().await?;
    conn.exec(include_str!("my_rota.sql"), params! { "user_id" => user_id }).await
}
