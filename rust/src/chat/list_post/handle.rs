use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::chat::list_post::{ChatListPost, KIND_CHAT_LIST_POST};
pub(crate) async fn list_post(
    db_service: &impl DbService,
    user_id: u64,
    user_type: u8,
    wanted: &ChatListPost,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<ChatListPost>; 1000],
) -> Result<usize, &'static str> {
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
    if invite_count == 1000 {
        return Err("a read of 1,000 invites is cut short");
    }
    let invites = unsafe {
        std::slice::from_raw_parts(
            found_invites.as_ptr() as *const crate::graph::list_link::GraphListLink,
            invite_count,
        )
    };
    let count = db_service
        .filter1000(
            crate::chat::list_post::KIND_CHAT_LIST_POST,
            |chat_list_post: &ChatListPost| {
                chat_list_post.passes_filter(wanted, ops)
                    && (user_type != crate::user::list_id::UserListId::USER_TYPE_STAFF
                        || chat_list_post.user_id == user_id
                        || invites.iter().any(|invite| invite.a_id == chat_list_post.id))
            },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|chat_list_post| {
            unsafe { chat_list_post.assume_init_mut() }.list_post()
        });
    Ok(count)
}
pub(crate) async fn post_list_post(
    db_service: &(impl DbService + IdService),
    user_id: u64,
    user_type: u8,
    body: ChatListPost,
) -> Result<ChatListPost, &'static str> {
    if user_type == crate::user::list_id::UserListId::USER_TYPE_STAFF
        && body.user_id != user_id
    {
        return Err("staff may create only their own posts");
    }
    let next_id = db_service.next_id().await;
    let mut chat_list_post = body;
    chat_list_post.id = next_id.id();
    chat_list_post.kind = u16::from(crate::chat::list_post::KIND_CHAT_LIST_POST);
    chat_list_post.timestamp = chrono::Utc::now().timestamp_millis() as u64;
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&chat_list_post as *const ChatListPost) as *const u8,
                std::mem::size_of::<ChatListPost>(),
            )
        })
        .await?;
    next_id.commit();
    chat_list_post.post_list_post();
    Ok(chat_list_post)
}
pub(crate) async fn put_list_post(
    db_service: &impl DbService,
    body: ChatListPost,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<ChatListPost>(body.id).await? {
        Some(_) => {
            let mut chat_list_post = body;
            chat_list_post.kind = u16::from(KIND_CHAT_LIST_POST);
            chat_list_post.put_list_post();
            db_service
                .update_with_id(
                    chat_list_post.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&chat_list_post as *const ChatListPost) as *const u8,
                            std::mem::size_of::<ChatListPost>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_post_user_id(
    db_service: &impl DbService,
    id: u64,
    user_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<ChatListPost>(id).await? {
        Some(mut chat_list_post) => {
            chat_list_post.user_id = user_id;
            chat_list_post.patch_list_post_user_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&chat_list_post as *const ChatListPost) as *const u8,
                            std::mem::size_of::<ChatListPost>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_post_post_type(
    db_service: &impl DbService,
    id: u64,
    post_type: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<ChatListPost>(id).await? {
        Some(mut chat_list_post) => {
            chat_list_post.post_type = post_type;
            chat_list_post.patch_list_post_post_type();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&chat_list_post as *const ChatListPost) as *const u8,
                            std::mem::size_of::<ChatListPost>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_post_timestamp(
    db_service: &impl DbService,
    id: u64,
    timestamp: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<ChatListPost>(id).await? {
        Some(mut chat_list_post) => {
            chat_list_post.timestamp = timestamp;
            chat_list_post.patch_list_post_timestamp();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&chat_list_post as *const ChatListPost) as *const u8,
                            std::mem::size_of::<ChatListPost>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
