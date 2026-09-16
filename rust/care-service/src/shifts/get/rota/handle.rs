use mysql_async::prelude::*;
use mysql_async::Pool;

use super::ShiftGetRota;

pub(crate) async fn rota(pool: &Pool) -> Result<Vec<ShiftGetRota>, Box<dyn std::error::Error + Send + Sync>> {
    let mut conn = pool.get_conn().await?;
    conn.query::<String, _>(include_str!("rota.sql"))
        .await?
        .iter()
        .map(|shift| serde_json::from_str(shift))
        .collect::<Result<Vec<_>, _>>()
        .map_err(Into::into)
}
