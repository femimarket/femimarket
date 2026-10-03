use crate::chat::list_post::ChatListPost;
use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::chat::pin::{ChatPin, KIND_CHAT_PIN};
pub(crate) async fn pin(
    db_service: &impl DbService,
    user_id: u64,
    user_type: u8,
    wanted: &ChatPin,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<ChatPin>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            crate::chat::pin::KIND_CHAT_PIN,
            |chat_pin: &ChatPin| {
                chat_pin.passes_filter(wanted, ops)
                    && (user_type != crate::user::list_id::UserListId::USER_TYPE_STAFF
                        || chat_pin.user_id == user_id)
            },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|chat_pin| unsafe { chat_pin.assume_init_mut() }.pin());
    Ok(count)
}
pub(crate) async fn post_pin(
    db_service: &(impl DbService + IdService),
    user_id: u64,
    user_type: u8,
    body: ChatPin,
) -> Result<ChatPin, &'static str> {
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
                "staff may create only their own pins, on their own or invited posts",
            );
        }
    }
    let mut found: [std::mem::MaybeUninit<ChatPin>; 1000] = unsafe {
        std::mem::MaybeUninit::uninit().assume_init()
    };
    let existing = db_service
        .filter1000(
            crate::chat::pin::KIND_CHAT_PIN,
            |chat_pin: &ChatPin| {
                chat_pin.user_id == body.user_id && chat_pin.post_id == body.post_id
            },
            &mut found,
        )
        .await?;
    if existing != 0 {
        return Err("this person already has a pin on this post");
    }
    let next_id = db_service.next_id().await;
    let mut chat_pin = body;
    chat_pin.id = next_id.id();
    chat_pin.kind = u16::from(crate::chat::pin::KIND_CHAT_PIN);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&chat_pin as *const ChatPin) as *const u8,
                std::mem::size_of::<ChatPin>(),
            )
        })
        .await?;
    next_id.commit();
    chat_pin.post_pin();
    Ok(chat_pin)
}
pub(crate) async fn put_pin(
    db_service: &impl DbService,
    body: ChatPin,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<ChatPin>(body.id).await? {
        Some(_) => {
            let mut chat_pin = body;
            chat_pin.kind = u16::from(KIND_CHAT_PIN);
            chat_pin.put_pin();
            db_service
                .update_with_id(
                    chat_pin.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&chat_pin as *const ChatPin) as *const u8,
                            std::mem::size_of::<ChatPin>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_pin_user_id(
    db_service: &impl DbService,
    id: u64,
    user_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<ChatPin>(id).await? {
        Some(mut chat_pin) => {
            chat_pin.user_id = user_id;
            chat_pin.patch_pin_user_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&chat_pin as *const ChatPin) as *const u8,
                            std::mem::size_of::<ChatPin>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_pin_post_id(
    db_service: &impl DbService,
    id: u64,
    post_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<ChatPin>(id).await? {
        Some(mut chat_pin) => {
            chat_pin.post_id = post_id;
            chat_pin.patch_pin_post_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&chat_pin as *const ChatPin) as *const u8,
                            std::mem::size_of::<ChatPin>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_pin_pinned(
    db_service: &impl DbService,
    user_id: u64,
    user_type: u8,
    id: u64,
    pinned: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<ChatPin>(id).await? {
        Some(
            mut chat_pin,
        ) if chat_pin.kind == u16::from(crate::chat::pin::KIND_CHAT_PIN) => {
            if user_type == crate::user::list_id::UserListId::USER_TYPE_STAFF
                && chat_pin.user_id != user_id
            {
                return Err("staff may patch only their own pins");
            }
            chat_pin.pinned = pinned;
            chat_pin.patch_pin_pinned();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&chat_pin as *const ChatPin) as *const u8,
                            std::mem::size_of::<ChatPin>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        _ => Ok(None),
    }
}
