use matrix_sdk::authentication::SessionTokens;
use matrix_sdk::authentication::matrix::MatrixSession;
use matrix_sdk::config::SyncSettings;
use matrix_sdk::ruma::events::relation::Thread;
use matrix_sdk::ruma::events::room::member::StrippedRoomMemberEvent;
use matrix_sdk::ruma::events::room::message::{OriginalSyncRoomMessageEvent, Relation, RoomMessageEventContent};
use matrix_sdk::ruma::{EventId, OwnedDeviceId, OwnedRoomId, OwnedUserId, RoomId};
use matrix_sdk::{Client, Room, RoomState, SessionMeta};
use mysql_async::prelude::*;
use mysql_async::{params, Pool};

use crate::posts::Post;

#[derive(serde::Deserialize)]
struct WhoAmI {
    device_id: OwnedDeviceId,
}

pub async fn serve(
    database_url: &str,
    matrix_url: &str,
    room_id: OwnedRoomId,
    access_token: String,
    bot_id: OwnedUserId,
) -> Result<(), Box<dyn std::error::Error>> {
    let pool = Pool::new(database_url);
    let whoami: WhoAmI = reqwest::Client::new()
        .get(format!("{matrix_url}/_matrix/client/v3/account/whoami"))
        .bearer_auth(&access_token)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let client = Client::builder().homeserver_url(matrix_url).build().await?;
    client
        .restore_session(MatrixSession {
            meta: SessionMeta { user_id: bot_id.clone(), device_id: whoami.device_id },
            tokens: SessionTokens { access_token, refresh_token: None },
        })
        .await?;
    client.add_event_handler(|event: StrippedRoomMemberEvent, client: Client, room: Room| async move {
        if room.state() == RoomState::Invited && client.user_id() == Some(&*event.state_key) {
            room.join().await?;
        }
        Ok::<_, matrix_sdk::Error>(())
    });
    client.add_event_handler(move |event: OriginalSyncRoomMessageEvent, client: Client, room: Room| {
        let pool = pool.clone();
        let management = room_id.clone();
        let bot_id = bot_id.clone();
        async move {
            if event.sender == bot_id {
                return Ok(());
            }
            let mut conn = pool.get_conn().await?;
            let root = match &event.content.relates_to {
                Some(Relation::Thread(thread)) => Some(thread.event_id.clone()),
                Some(Relation::Reply(reply)) => Some(reply.in_reply_to.event_id.clone()),
                _ => None,
            };
            let text = format!("{}: {}", event.sender, event.content.body());
            let post = match &root {
                Some(root) => {
                    conn.exec_first::<Post, _, _>(include_str!("post.sql"), params! { "thread_id" => root.as_str() })
                        .await?
                }
                None => None,
            };
            if room.room_id() == management {
                let Some(post) = post else { return Ok(()) };
                let dm = client
                    .get_room(&RoomId::parse(&post.room_id)?)
                    .ok_or_else(|| format!("not in room {}", post.room_id))?;
                let mut content = RoomMessageEventContent::text_plain(text);
                content.relates_to = Some(Relation::Thread(Thread::without_fallback(EventId::parse(&post.parent_thread_id)?)));
                dm.send(content).await?;
                return Ok(());
            }
            let management_room = client.get_room(&management).ok_or_else(|| format!("not in room {management}"))?;
            if let Some(post) = post {
                let mut content = RoomMessageEventContent::text_plain(text);
                content.relates_to = Some(Relation::Thread(Thread::without_fallback(EventId::parse(&post.thread_id)?)));
                management_room.send(content).await?;
                return Ok(());
            }
            let sent = management_room.send(RoomMessageEventContent::text_plain(text)).await?;
            conn.exec_drop(
                include_str!("insert.sql"),
                params! {
                    "room_id" => room.room_id().as_str(),
                    "thread_id" => sent.response.event_id.as_str(),
                    "parent_thread_id" => event.event_id.as_str(),
                },
            )
            .await?;
            Ok::<_, Box<dyn std::error::Error + Send + Sync>>(())
        }
    });
    client.sync(SyncSettings::default()).await?;
    Ok(())
}
