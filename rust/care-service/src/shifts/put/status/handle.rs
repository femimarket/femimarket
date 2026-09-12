use mysql_async::prelude::*;
use mysql_async::{params, Pool};

use crate::shifts::put::status::ShiftPutStatus;
use crate::shifts::Shift;

pub(crate) async fn status(pool: &Pool, id: String, updated_by: String, body: ShiftPutStatus) -> Result<Option<Shift>, mysql_async::Error> {
    let mut conn = pool.get_conn().await?;
    conn.exec_drop(
        include_str!("status.sql"),
        params! {
            "status" => body.status,
            "reason" => body.reason,
            "updated_by" => updated_by,
            "id" => &id,
        },
    )
    .await?;
    crate::shifts::get::id::handle::id(pool, &id).await
}
