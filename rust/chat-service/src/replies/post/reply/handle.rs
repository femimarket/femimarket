use mysql_async::prelude::*;
use mysql_async::{params, Pool};

use super::ReplyPostReply;
use crate::replies::Reply;

pub(crate) async fn reply(pool: &Pool, user_id: String, body: ReplyPostReply) -> Result<Option<Reply>, mysql_async::Error> {
    let mut conn = pool.get_conn().await?;
    conn.exec_first(
        include_str!("reply.sql"),
        params! { "post_id" => body.post_id, "user_id" => user_id, "body" => body.body },
    )
    .await
}
