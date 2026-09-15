use mysql_async::prelude::*;
use mysql_async::{params, Pool};

use crate::users::put::address::UserPutAddress;
use crate::users::User;

pub(crate) async fn address(pool: &Pool, id: String, updated_by: String, body: UserPutAddress) -> Result<Option<User>, mysql_async::Error> {
    let mut conn = pool.get_conn().await?;
    conn.exec_drop(
        include_str!("address.sql"),
        params! {
            "address_line1" => body.address_line1,
            "address_line2" => body.address_line2,
            "town" => body.town,
            "postcode" => body.postcode,
            "country" => body.country,
            "reason" => body.reason,
            "updated_by" => updated_by,
            "id" => &id,
        },
    )
    .await?;
    crate::users::get::id::handle::id(pool, &id).await
}
