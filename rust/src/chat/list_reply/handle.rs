use crate::chat::list_post::ChatListPost;
use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::chat::list_reply::{ChatListReply, KIND_CHAT_LIST_REPLY};
pub(crate) async fn list_reply(
    db_service: &impl DbService,
    user_id: u64,
    user_type: u8,
    wanted: &ChatListReply,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<ChatListReply>; 1000],
) -> Result<usize, &'static str> {
    let mut found_own: [std::mem::MaybeUninit<ChatListPost>; 1000] = unsafe {
        std::mem::MaybeUninit::uninit().assume_init()
    };
    let own_count = match user_type {
        crate::user::list_id::UserListId::USER_TYPE_STAFF => {
            db_service
                .filter1000(
                    crate::chat::list_post::KIND_CHAT_LIST_POST,
                    |chat_list_post: &ChatListPost| chat_list_post.user_id == user_id,
                    &mut found_own,
                )
                .await?
        }
        _ => 0,
    };
    let own = unsafe {
        std::slice::from_raw_parts(found_own.as_ptr() as *const ChatListPost, own_count)
    };
    let mut found_invites: [std::mem::MaybeUninit<
        crate::graph::list_link::GraphListLink,
    >; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
    let invite_count = match user_type {
        crate::user::list_id::UserListId::USER_TYPE_STAFF => {
            db_service
                .filter1000(
                    crate::graph::list_link::KIND_GRAPH_LIST_LINK,
                    |link: &crate::graph::list_link::GraphListLink| {
                        link.link_type
                            == crate::graph::list_link::GraphListLink::LINK_TYPE_CHAT_LIST_POST_RECIPIENT
                            && link.b_id == user_id
                    },
                    &mut found_invites,
                )
                .await?
        }
        _ => 0,
    };
    if own_count == 1000 || invite_count == 1000 {
        return Err("a read of 1,000 posts or invites is cut short");
    }
    let invites = unsafe {
        std::slice::from_raw_parts(
            found_invites.as_ptr() as *const crate::graph::list_link::GraphListLink,
            invite_count,
        )
    };
    let count = db_service
        .filter1000(
            crate::chat::list_reply::KIND_CHAT_LIST_REPLY,
            |chat_list_reply: &ChatListReply| {
                chat_list_reply.passes_filter(wanted, ops)
                    && (user_type != crate::user::list_id::UserListId::USER_TYPE_STAFF
                        || own
                            .iter()
                            .any(|own_post| own_post.id == chat_list_reply.post_id)
                        || invites
                            .iter()
                            .any(|invite| invite.a_id == chat_list_reply.post_id))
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
    user_id: u64,
    user_type: u8,
    body: ChatListReply,
) -> Result<ChatListReply, &'static str> {
    if user_type == crate::user::list_id::UserListId::USER_TYPE_STAFF {
        let post = match db_service.id::<ChatListPost>(body.post_id).await? {
            Some(
                post,
            ) if post.kind == u16::from(crate::chat::list_post::KIND_CHAT_LIST_POST)
                && body.user_id == user_id => post,
            _ => {
                return Err(
                    "staff may reply only as themselves on their own or invited posts",
                );
            }
        };
        let mut found_invites: [std::mem::MaybeUninit<
            crate::graph::list_link::GraphListLink,
        >; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
        let invited = db_service
            .filter1000(
                crate::graph::list_link::KIND_GRAPH_LIST_LINK,
                |link: &crate::graph::list_link::GraphListLink| {
                    link.link_type
                        == crate::graph::list_link::GraphListLink::LINK_TYPE_CHAT_LIST_POST_RECIPIENT
                        && link.a_id == post.id && link.b_id == user_id
                },
                &mut found_invites,
            )
            .await?;
        if post.user_id != user_id && invited == 0 {
            return Err(
                "staff may reply only as themselves on their own or invited posts",
            );
        }
    }
    let next_id = db_service.next_id().await;
    let mut chat_list_reply = body;
    chat_list_reply.id = next_id.id();
    chat_list_reply.kind = u16::from(crate::chat::list_reply::KIND_CHAT_LIST_REPLY);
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
pub(crate) async fn patch_list_reply_asset_id(
    db_service: &impl DbService,
    id: u64,
    asset_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<ChatListReply>(id).await? {
        Some(mut chat_list_reply) => {
            chat_list_reply.asset_id = asset_id;
            chat_list_reply.patch_list_reply_asset_id();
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
