use crate::db_service::DbService;
use crate::id_service::IdService;

use crate::chat::list_reply::{ChatListReply, KIND_CHAT_LIST_REPLY};

pub(crate) async fn list_reply(db_service: &impl DbService, wanted: &ChatListReply, ops: u64) -> Result<Vec<ChatListReply>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<ChatListReply>; 1000]>::new_uninit().assume_init() };
    let count = db_service
        .filter1000(
            KIND_CHAT_LIST_REPLY,
            |reply: &ChatListReply| {
                reply.passes_filter(wanted, ops)
            },
            &mut found,
        )
        .await
        .map_err(|error| format!("{error:?}"))?;
    found[..count].iter_mut().for_each(|reply| unsafe { reply.assume_init_mut() }.list_reply());
    let mut replies = found[..count].iter().map(|reply| unsafe { reply.assume_init_read() }).collect::<Vec<_>>();
    replies.sort_by_key(|reply| reply.id);
    Ok(replies)
}

pub(crate) async fn post_list_reply(db_service: &(impl DbService + IdService), body: ChatListReply) -> Result<ChatListReply, Box<dyn std::error::Error + Send + Sync>> {
    let next_id = db_service.next_id().await;
    let mut reply = body;
    reply.id = next_id.id();
    reply.kind = u16::from(KIND_CHAT_LIST_REPLY);
    db_service.create_with_id(unsafe { std::slice::from_raw_parts((&reply as *const ChatListReply) as *const u8, std::mem::size_of::<ChatListReply>()) }).await.map_err(|error| format!("{error:?}"))?;
    next_id.commit();
    reply.post_list_reply();
    Ok(reply)
}

pub(crate) async fn put_list_reply(db_service: &impl DbService, body: ChatListReply) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<ChatListReply>(body.id).await.map_err(|error| format!("{error:?}"))? {
        Some(_) => {
            let mut reply = body;
            reply.kind = u16::from(KIND_CHAT_LIST_REPLY);
            reply.put_list_reply();
            db_service.update_with_id(reply.id, unsafe { std::slice::from_raw_parts((&reply as *const ChatListReply) as *const u8, std::mem::size_of::<ChatListReply>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_reply_post_id(db_service: &impl DbService, id: u64, post_id: u64) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<ChatListReply>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut reply) => {
            reply.post_id = post_id;
            reply.patch_list_reply_post_id();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&reply as *const ChatListReply) as *const u8, std::mem::size_of::<ChatListReply>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_reply_user_id(db_service: &impl DbService, id: u64, user_id: u64) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<ChatListReply>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut reply) => {
            reply.user_id = user_id;
            reply.patch_list_reply_user_id();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&reply as *const ChatListReply) as *const u8, std::mem::size_of::<ChatListReply>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_reply_body_id(db_service: &impl DbService, id: u64, body_id: u64) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<ChatListReply>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut reply) => {
            reply.body_id = body_id;
            reply.patch_list_reply_body_id();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&reply as *const ChatListReply) as *const u8, std::mem::size_of::<ChatListReply>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
