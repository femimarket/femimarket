use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::chat::list_post::{ChatListPost, KIND_CHAT_LIST_POST};
pub(crate) async fn list_post(
    db_service: &impl DbService,
    wanted: &ChatListPost,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<ChatListPost>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            KIND_CHAT_LIST_POST,
            |chat_list_post: &ChatListPost| {
                chat_list_post.passes_filter(wanted, ops)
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
    body: ChatListPost,
) -> Result<ChatListPost, &'static str> {
    let next_id = db_service.next_id().await;
    let mut chat_list_post = body;
    chat_list_post.id = next_id.id();
    chat_list_post.kind = u16::from(KIND_CHAT_LIST_POST);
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
pub(crate) async fn patch_list_post_body_id(
    db_service: &impl DbService,
    id: u64,
    body_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<ChatListPost>(id).await? {
        Some(mut chat_list_post) => {
            chat_list_post.body_id = body_id;
            chat_list_post.patch_list_post_body_id();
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
