use crate::asset::list_file::AssetListFile;
use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::graph::list_link::{GraphListLink, KIND_GRAPH_LIST_LINK};
pub(crate) async fn list_link(
    db_service: &impl DbService,
    user_id: u64,
    user_type: u8,
    wanted: &GraphListLink,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<GraphListLink>; 1000],
) -> Result<usize, &'static str> {
    let mut found_invites: [std::mem::MaybeUninit<GraphListLink>; 1000] = unsafe {
        std::mem::MaybeUninit::uninit().assume_init()
    };
    let invite_count = match user_type {
        crate::user::list_id::UserListId::USER_TYPE_STAFF => {
            db_service
                .filter1000(
                    crate::graph::list_link::KIND_GRAPH_LIST_LINK,
                    |link: &GraphListLink| {
                        link.link_type
                            == GraphListLink::LINK_TYPE_CHAT_LIST_POST_RECIPIENT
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
            found_invites.as_ptr() as *const GraphListLink,
            invite_count,
        )
    };
    let mut found_posts: [std::mem::MaybeUninit<
        crate::chat::list_post::ChatListPost,
    >; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
    let post_count = match user_type {
        crate::user::list_id::UserListId::USER_TYPE_STAFF => {
            db_service
                .filter1000(
                    crate::chat::list_post::KIND_CHAT_LIST_POST,
                    |post: &crate::chat::list_post::ChatListPost| {
                        post.user_id == user_id
                    },
                    &mut found_posts,
                )
                .await?
        }
        _ => 0,
    };
    if post_count == 1000 {
        return Err("a read of 1,000 own posts is cut short");
    }
    let posts = unsafe {
        std::slice::from_raw_parts(
            found_posts.as_ptr() as *const crate::chat::list_post::ChatListPost,
            post_count,
        )
    };
    let count = db_service
        .filter1000(
            crate::graph::list_link::KIND_GRAPH_LIST_LINK,
            |link: &GraphListLink| {
                link.passes_filter(wanted, ops)
                    && (user_type != crate::user::list_id::UserListId::USER_TYPE_STAFF
                        || link.link_type == GraphListLink::LINK_TYPE_USER_TYPE_CLOCK_IN
                        || link.link_type == GraphListLink::LINK_TYPE_USER_TYPE_CLOCK_OUT
                        || ((link.link_type
                            == GraphListLink::LINK_TYPE_CHAT_LIST_POST_RECIPIENT
                            || link.link_type
                                == GraphListLink::LINK_TYPE_CHAT_POST_SHIFT)
                            && (posts.iter().any(|post| post.id == link.a_id)
                                || invites.iter().any(|invite| invite.a_id == link.a_id))))
            },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|link| unsafe { link.assume_init_mut() }.list_link());
    Ok(count)
}
pub(crate) async fn post_list_link(
    db_service: &(impl DbService + IdService),
    user_id: u64,
    user_type: u8,
    body: GraphListLink,
) -> Result<GraphListLink, &'static str> {
    if user_type == crate::user::list_id::UserListId::USER_TYPE_STAFF {
        match body.link_type {
            GraphListLink::LINK_TYPE_ASSET_CAN_READ => {
                match db_service.id::<AssetListFile>(body.a_id).await? {
                    Some(
                        file,
                    ) if file.kind
                        == u16::from(crate::asset::list_file::KIND_ASSET_LIST_FILE)
                        && file.user_id == user_id => {}
                    _ => return Err("staff may give read only on their own files"),
                }
            }
            GraphListLink::LINK_TYPE_CHAT_LIST_POST_RECIPIENT
            | GraphListLink::LINK_TYPE_CHAT_POST_SHIFT => {
                match db_service
                    .id::<crate::chat::list_post::ChatListPost>(body.a_id)
                    .await?
                {
                    Some(
                        post,
                    ) if post.kind
                        == u16::from(crate::chat::list_post::KIND_CHAT_LIST_POST)
                        && post.user_id == user_id => {}
                    _ => return Err("staff may link only their own chats"),
                }
            }
            _ => return Err("staff may create only read, recipient and shift links"),
        }
    }
    let next_id = db_service.next_id().await;
    let mut graph_list_link = body;
    graph_list_link.id = next_id.id();
    graph_list_link.kind = u16::from(crate::graph::list_link::KIND_GRAPH_LIST_LINK);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&graph_list_link as *const GraphListLink) as *const u8,
                std::mem::size_of::<GraphListLink>(),
            )
        })
        .await?;
    next_id.commit();
    graph_list_link.post_list_link();
    Ok(graph_list_link)
}
pub(crate) async fn put_list_link(
    db_service: &impl DbService,
    body: GraphListLink,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<GraphListLink>(body.id).await? {
        Some(_) => {
            let mut graph_list_link = body;
            graph_list_link.kind = u16::from(KIND_GRAPH_LIST_LINK);
            graph_list_link.put_list_link();
            db_service
                .update_with_id(
                    graph_list_link.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&graph_list_link as *const GraphListLink) as *const u8,
                            std::mem::size_of::<GraphListLink>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_link_a_id(
    db_service: &impl DbService,
    id: u64,
    a_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<GraphListLink>(id).await? {
        Some(mut graph_list_link) => {
            graph_list_link.a_id = a_id;
            graph_list_link.patch_list_link_a_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&graph_list_link as *const GraphListLink) as *const u8,
                            std::mem::size_of::<GraphListLink>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_link_b_id(
    db_service: &impl DbService,
    id: u64,
    b_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<GraphListLink>(id).await? {
        Some(mut graph_list_link) => {
            graph_list_link.b_id = b_id;
            graph_list_link.patch_list_link_b_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&graph_list_link as *const GraphListLink) as *const u8,
                            std::mem::size_of::<GraphListLink>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_link_link_type(
    db_service: &impl DbService,
    id: u64,
    link_type: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<GraphListLink>(id).await? {
        Some(mut graph_list_link) => {
            graph_list_link.link_type = link_type;
            graph_list_link.patch_list_link_link_type();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&graph_list_link as *const GraphListLink) as *const u8,
                            std::mem::size_of::<GraphListLink>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
