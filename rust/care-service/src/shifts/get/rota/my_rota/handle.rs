use mysql_async::prelude::*;
use mysql_async::{params, Pool};

use crate::shifts::get::rota::ShiftGetRota;

pub(crate) async fn my_rota(pool: &Pool, user_id: &str) -> Result<Vec<ShiftGetRota>, Box<dyn std::error::Error + Send + Sync>> {
    let mut conn = pool.get_conn().await?;
    conn.exec::<String, _, _>(include_str!("my_rota.sql"), params! { "user_id" => user_id })
        .await?
        .iter()
        .map(|shift| serde_json::from_str(shift))
        .collect::<Result<Vec<_>, _>>()
        .map_err(Into::into)
}
