use matrix_sdk::ruma::events::room::message::{Relation, RoomMessageEventContent};
use matrix_sdk::ruma::EventId;

use super::ThreadPostReply;
use crate::commands::serve::AppState;
use crate::threads::Thread;

pub(crate) async fn reply(state: &AppState, thread: &Thread, body: ThreadPostReply) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let room = state.client.get_room(&state.room_id).ok_or_else(|| format!("not in room {}", state.room_id))?;
    let mut content = RoomMessageEventContent::text_plain(format!("{}: {}", body.user_id, body.body));
    content.relates_to = Some(Relation::Thread(matrix_sdk::ruma::events::relation::Thread::without_fallback(EventId::parse(&thread.event_id)?)));
    let sent = room.send(content).await?;
    Ok(sent.response.event_id.to_string())
}
