use mysql_async::prelude::*;
use mysql_async::{params, Pool};

use crate::users::User;

pub(crate) async fn login_anonymously(pool: &Pool) -> Result<Option<User>, mysql_async::Error> {
    let mut conn = pool.get_conn().await?;
    conn.exec_first(
        include_str!("login_anonymously.sql"),
        params! {
            "username" => uuid::Uuid::new_v4().to_string(),
            "password" => uuid::Uuid::new_v4().to_string(),
        },
    )
    .await
}
