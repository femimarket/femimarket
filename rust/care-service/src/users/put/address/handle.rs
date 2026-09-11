use mysql_async::prelude::*;
use mysql_async::{params, Pool};

use crate::users::put::address::UserPutAddress;
use crate::users::User;

pub(crate) async fn address(pool: &Pool, id: String, matrix_id: i32, body: UserPutAddress) -> Result<Option<User>, mysql_async::Error> {
    let mut conn = pool.get_conn().await?;
    conn.exec_drop(
        include_str!("address.sql"),
        params! {
            "matrix_id" => matrix_id,
            "address_line1" => body.address_line1,
            "address_line2" => body.address_line2,
            "town" => body.town,
            "postcode" => body.postcode,
            "country" => body.country,
            "reason" => body.reason,
            "id" => &id,
        },
    )
    .await?;
    crate::users::get::id::handle::id(pool, &id).await
}
