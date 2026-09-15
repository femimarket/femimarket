use mysql_async::prelude::*;
use mysql_async::{params, Pool};

use crate::users::post::companies::UserPostCompany;
use crate::users::User;

pub(crate) async fn companies(pool: &Pool, created_by: String, body: UserPostCompany) -> Result<Option<User>, mysql_async::Error> {
    let mut conn = pool.get_conn().await?;
    conn.exec_first(
        include_str!("companies.sql"),
        params! {
            "first_name" => body.first_name,
            "created_by" => created_by,
            "reason" => body.reason,
            "username" => uuid::Uuid::new_v4().to_string(),
            "password" => uuid::Uuid::new_v4().to_string(),
        },
    )
    .await
}
