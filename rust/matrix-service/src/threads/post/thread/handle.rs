use matrix_sdk::ruma::events::room::message::RoomMessageEventContent;
use mysql_async::prelude::*;
use mysql_async::params;

use super::ThreadPostThread;
use crate::commands::serve::AppState;
use crate::threads::Thread;

pub(crate) async fn thread(state: &AppState, body: ThreadPostThread) -> Result<Option<Thread>, Box<dyn std::error::Error + Send + Sync>> {
    let room = state.client.get_room(&state.room_id).ok_or_else(|| format!("not in room {}", state.room_id))?;
    let sent = room.send(RoomMessageEventContent::text_plain(format!("{}: {}", body.user_id, body.body))).await?;
    let mut conn = state.pool.get_conn().await?;
    Ok(conn
        .exec_first(
            include_str!("thread.sql"),
            params! { "post_id" => body.id, "event_id" => sent.response.event_id.as_str() },
        )
        .await?)
}
