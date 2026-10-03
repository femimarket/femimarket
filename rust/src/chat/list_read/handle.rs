use crate::chat::list_post::ChatListPost;
use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::chat::list_read::{ChatListRead, KIND_CHAT_LIST_READ};
pub(crate) async fn list_read(
    db_service: &impl DbService,
    user_id: u64,
    user_type: u8,
    wanted: &ChatListRead,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<ChatListRead>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            crate::chat::list_read::KIND_CHAT_LIST_READ,
            |chat_list_read: &ChatListRead| {
                chat_list_read.passes_filter(wanted, ops)
                    && (user_type != crate::user::list_id::UserListId::USER_TYPE_STAFF
                        || chat_list_read.user_id == user_id)
            },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|chat_list_read| {
            unsafe { chat_list_read.assume_init_mut() }.list_read()
        });
    Ok(count)
}
pub(crate) async fn post_list_read(
    db_service: &(impl DbService + IdService),
    user_id: u64,
    user_type: u8,
    body: ChatListRead,
) -> Result<ChatListRead, &'static str> {
    let post = match db_service.id::<ChatListPost>(body.post_id).await? {
        Some(
            post,
        ) if post.kind == u16::from(crate::chat::list_post::KIND_CHAT_LIST_POST) => post,
        _ => return Err("no such post"),
    };
    if user_type == crate::user::list_id::UserListId::USER_TYPE_STAFF {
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
        if body.user_id != user_id || (post.user_id != user_id && invited == 0) {
            return Err(
                "staff may create only their own reads, on their own or invited posts",
            );
        }
    }
    let mut found: [std::mem::MaybeUninit<ChatListRead>; 1000] = unsafe {
        std::mem::MaybeUninit::uninit().assume_init()
    };
    let existing = db_service
        .filter1000(
            crate::chat::list_read::KIND_CHAT_LIST_READ,
            |chat_list_read: &ChatListRead| {
                chat_list_read.user_id == body.user_id
                    && chat_list_read.post_id == body.post_id
            },
            &mut found,
        )
        .await?;
    if existing != 0 {
        return Err("this person already has a read on this post");
    }
    let next_id = db_service.next_id().await;
    let mut chat_list_read = body;
    chat_list_read.id = next_id.id();
    chat_list_read.kind = u16::from(crate::chat::list_read::KIND_CHAT_LIST_READ);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&chat_list_read as *const ChatListRead) as *const u8,
                std::mem::size_of::<ChatListRead>(),
            )
        })
        .await?;
    next_id.commit();
    chat_list_read.post_list_read();
    Ok(chat_list_read)
}
pub(crate) async fn put_list_read(
    db_service: &impl DbService,
    body: ChatListRead,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<ChatListRead>(body.id).await? {
        Some(_) => {
            let mut chat_list_read = body;
            chat_list_read.kind = u16::from(KIND_CHAT_LIST_READ);
            chat_list_read.put_list_read();
            db_service
                .update_with_id(
                    chat_list_read.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&chat_list_read as *const ChatListRead) as *const u8,
                            std::mem::size_of::<ChatListRead>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_read_user_id(
    db_service: &impl DbService,
    id: u64,
    user_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<ChatListRead>(id).await? {
        Some(mut chat_list_read) => {
            chat_list_read.user_id = user_id;
            chat_list_read.patch_list_read_user_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&chat_list_read as *const ChatListRead) as *const u8,
                            std::mem::size_of::<ChatListRead>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_read_post_id(
    db_service: &impl DbService,
    id: u64,
    post_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<ChatListRead>(id).await? {
        Some(mut chat_list_read) => {
            chat_list_read.post_id = post_id;
            chat_list_read.patch_list_read_post_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&chat_list_read as *const ChatListRead) as *const u8,
                            std::mem::size_of::<ChatListRead>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_read_timestamp(
    db_service: &impl DbService,
    user_id: u64,
    user_type: u8,
    id: u64,
    timestamp: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<ChatListRead>(id).await? {
        Some(
            mut chat_list_read,
        ) if chat_list_read.kind
            == u16::from(crate::chat::list_read::KIND_CHAT_LIST_READ) => {
            if user_type == crate::user::list_id::UserListId::USER_TYPE_STAFF
                && chat_list_read.user_id != user_id
            {
                return Err("staff may patch only their own reads");
            }
            chat_list_read.timestamp = timestamp;
            chat_list_read.patch_list_read_timestamp();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&chat_list_read as *const ChatListRead) as *const u8,
                            std::mem::size_of::<ChatListRead>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        _ => Ok(None),
    }
}
