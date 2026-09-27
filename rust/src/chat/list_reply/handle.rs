use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::chat::list_reply::{ChatListReply, KIND_CHAT_LIST_REPLY};
pub(crate) async fn list_reply(
    db_service: &impl DbService,
    wanted: &ChatListReply,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<ChatListReply>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            KIND_CHAT_LIST_REPLY,
            |chat_list_reply: &ChatListReply| {
                chat_list_reply.passes_filter(wanted, ops)
            },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|chat_list_reply| {
            unsafe { chat_list_reply.assume_init_mut() }.list_reply()
        });
    Ok(count)
}
pub(crate) async fn post_list_reply(
    db_service: &(impl DbService + IdService),
    body: ChatListReply,
) -> Result<ChatListReply, &'static str> {
    let next_id = db_service.next_id().await;
    let mut chat_list_reply = body;
    chat_list_reply.id = next_id.id();
    chat_list_reply.kind = u16::from(KIND_CHAT_LIST_REPLY);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&chat_list_reply as *const ChatListReply) as *const u8,
                std::mem::size_of::<ChatListReply>(),
            )
        })
        .await?;
    next_id.commit();
    chat_list_reply.post_list_reply();
    Ok(chat_list_reply)
}
pub(crate) async fn put_list_reply(
    db_service: &impl DbService,
    body: ChatListReply,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<ChatListReply>(body.id).await? {
        Some(_) => {
            let mut chat_list_reply = body;
            chat_list_reply.kind = u16::from(KIND_CHAT_LIST_REPLY);
            chat_list_reply.put_list_reply();
            db_service
                .update_with_id(
                    chat_list_reply.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&chat_list_reply as *const ChatListReply) as *const u8,
                            std::mem::size_of::<ChatListReply>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_reply_post_id(
    db_service: &impl DbService,
    id: u64,
    post_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<ChatListReply>(id).await? {
        Some(mut chat_list_reply) => {
            chat_list_reply.post_id = post_id;
            chat_list_reply.patch_list_reply_post_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&chat_list_reply as *const ChatListReply) as *const u8,
                            std::mem::size_of::<ChatListReply>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_reply_user_id(
    db_service: &impl DbService,
    id: u64,
    user_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<ChatListReply>(id).await? {
        Some(mut chat_list_reply) => {
            chat_list_reply.user_id = user_id;
            chat_list_reply.patch_list_reply_user_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&chat_list_reply as *const ChatListReply) as *const u8,
                            std::mem::size_of::<ChatListReply>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_reply_body_id(
    db_service: &impl DbService,
    id: u64,
    body_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<ChatListReply>(id).await? {
        Some(mut chat_list_reply) => {
            chat_list_reply.body_id = body_id;
            chat_list_reply.patch_list_reply_body_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&chat_list_reply as *const ChatListReply) as *const u8,
                            std::mem::size_of::<ChatListReply>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
