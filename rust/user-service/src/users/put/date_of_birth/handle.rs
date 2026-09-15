use mysql_async::prelude::*;
use mysql_async::{params, Pool};

use crate::users::put::date_of_birth::UserPutDateOfBirth;
use crate::users::User;

pub(crate) async fn date_of_birth(pool: &Pool, id: String, updated_by: String, body: UserPutDateOfBirth) -> Result<Option<User>, mysql_async::Error> {
    let mut conn = pool.get_conn().await?;
    conn.exec_drop(
        include_str!("date_of_birth.sql"),
        params! {
            "date_of_birth" => body.date_of_birth,
            "reason" => body.reason,
            "updated_by" => updated_by,
            "id" => &id,
        },
    )
    .await?;
    crate::users::get::id::handle::id(pool, &id).await
}
