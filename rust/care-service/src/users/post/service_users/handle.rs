use mysql_async::prelude::*;
use mysql_async::{params, Pool};

use crate::users::post::service_users::UserServiceUser;
use crate::users::User;

pub(crate) async fn service_users(pool: &Pool, created_by: String, company_id: Option<String>, body: UserServiceUser) -> Result<Option<User>, mysql_async::Error> {
    let mut conn = pool.get_conn().await?;
    conn.exec_first(
        include_str!("service_users.sql"),
        params! {
            "first_name" => body.first_name,
            "last_name" => body.last_name,
            "created_by" => created_by,
            "company_id" => company_id,
            "reason" => body.reason,
        },
    )
    .await
}
