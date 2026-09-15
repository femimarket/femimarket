use mysql_async::prelude::*;
use mysql_async::{params, Pool};

use crate::users::User;

pub(crate) async fn me(pool: &Pool, password: &str) -> Result<Option<User>, mysql_async::Error> {
    let mut conn = pool.get_conn().await?;
    conn.exec_first(include_str!("me.sql"), params! { "password" => password }).await
}

pub async fn request(user_url: &str, password: &str) -> Result<User, reqwest::Error> {
    reqwest::Client::new()
        .get(format!("{user_url}/users/me"))
        .bearer_auth(password)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await
}
