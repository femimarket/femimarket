use mysql_async::prelude::*;
use mysql_async::{params, Pool};

use super::PostPostPost;
use crate::posts::Post;

pub(crate) async fn post(pool: &Pool, user_id: String, body: PostPostPost) -> Result<Option<Post>, mysql_async::Error> {
    let mut conn = pool.get_conn().await?;
    conn.exec_first(include_str!("post.sql"), params! { "user_id" => user_id, "body" => body.body }).await
}
