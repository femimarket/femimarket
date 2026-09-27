use crate::db_service::DbService;
use crate::id_service::IdService;

use crate::chat::list_post::{ChatListPost, KIND_CHAT_LIST_POST};

pub(crate) async fn list_post(db_service: &impl DbService, wanted: &ChatListPost, ops: u64) -> Result<Vec<ChatListPost>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<ChatListPost>; 1000]>::new_uninit().assume_init() };
    let count = db_service
        .filter1000(
            KIND_CHAT_LIST_POST,
            |post: &ChatListPost| {
                post.passes_filter(wanted, ops)
            },
            &mut found,
        )
        .await
        .map_err(|error| format!("{error:?}"))?;
    found[..count].iter_mut().for_each(|post| unsafe { post.assume_init_mut() }.list_post());
    let mut posts = found[..count].iter().map(|post| unsafe { post.assume_init_read() }).collect::<Vec<_>>();
    posts.sort_by_key(|post| post.id);
    Ok(posts)
}

pub(crate) async fn post_list_post(db_service: &(impl DbService + IdService), body: ChatListPost) -> Result<ChatListPost, Box<dyn std::error::Error + Send + Sync>> {
    let next_id = db_service.next_id().await;
    let mut post = body;
    post.id = next_id.id();
    post.kind = u16::from(KIND_CHAT_LIST_POST);
    db_service.create_with_id(unsafe { std::slice::from_raw_parts((&post as *const ChatListPost) as *const u8, std::mem::size_of::<ChatListPost>()) }).await.map_err(|error| format!("{error:?}"))?;
    next_id.commit();
    post.post_list_post();
    Ok(post)
}

pub(crate) async fn put_list_post(db_service: &impl DbService, body: ChatListPost) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<ChatListPost>(body.id).await.map_err(|error| format!("{error:?}"))? {
        Some(_) => {
            let mut post = body;
            post.kind = u16::from(KIND_CHAT_LIST_POST);
            post.put_list_post();
            db_service.update_with_id(post.id, unsafe { std::slice::from_raw_parts((&post as *const ChatListPost) as *const u8, std::mem::size_of::<ChatListPost>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_post_user_id(db_service: &impl DbService, id: u64, user_id: u64) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<ChatListPost>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut post) => {
            post.user_id = user_id;
            post.patch_list_post_user_id();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&post as *const ChatListPost) as *const u8, std::mem::size_of::<ChatListPost>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_post_body_id(db_service: &impl DbService, id: u64, body_id: u64) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<ChatListPost>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut post) => {
            post.body_id = body_id;
            post.patch_list_post_body_id();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&post as *const ChatListPost) as *const u8, std::mem::size_of::<ChatListPost>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
