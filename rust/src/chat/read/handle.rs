// use crate::chat::list_post::ChatListPost;
// use crate::db_service::DbService;
// use crate::id_service::IdService;
// use crate::chat::read::{ChatRead, KIND_CHAT_READ};
// pub(crate) async fn read(
//     db_service: &impl DbService,
//     user_id: u64,
//     user_type: u8,
//     wanted: &ChatRead,
//     ops: u64,
//     found: &mut [std::mem::MaybeUninit<ChatRead>; 1000],
// ) -> Result<usize, &'static str> {
//     let count = db_service
//         .filter1000(
//             crate::chat::read::KIND_CHAT_READ,
//             |chat_read: &ChatRead| {
//                 chat_read.passes_filter(wanted, ops)
//                     && (user_type != crate::user::list_id::UserListId::USER_TYPE_STAFF
//                         || chat_read.user_id == user_id)
//             },
//             found,
//         )
//         .await?;
//     found[..count]
//         .iter_mut()
//         .for_each(|chat_read| unsafe { chat_read.assume_init_mut() }.read());
//     Ok(count)
// }
// pub(crate) async fn post_read(
//     db_service: &(impl DbService + IdService),
//     user_id: u64,
//     user_type: u8,
//     body: ChatRead,
// ) -> Result<ChatRead, &'static str> {
//     let post = match db_service.id::<ChatListPost>(body.post_id).await? {
//         Some(
//             post,
//         ) if post.kind == u16::from(crate::chat::list_post::KIND_CHAT_LIST_POST) => post,
//         _ => return Err("no such post"),
//     };
//     if user_type == crate::user::list_id::UserListId::USER_TYPE_STAFF {
//         let mut found_invites: [std::mem::MaybeUninit<
//             crate::graph::list_link::GraphListLink,
//         >; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
//         let invited = db_service
//             .filter1000(
//                 crate::graph::list_link::KIND_GRAPH_LIST_LINK,
//                 |link: &crate::graph::list_link::GraphListLink| {
//                     link.link_type
//                         == crate::graph::list_link::GraphListLink::LINK_TYPE_CHAT_LIST_POST_RECIPIENT
//                         && link.a_id == post.id && link.b_id == user_id
//                 },
//                 &mut found_invites,
//             )
//             .await?;
//         if body.user_id != user_id || (post.user_id != user_id && invited == 0) {
//             return Err(
//                 "staff may create only their own reads, on their own or invited posts",
//             );
//         }
//     }
//     let mut found: [std::mem::MaybeUninit<ChatRead>; 1000] = unsafe {
//         std::mem::MaybeUninit::uninit().assume_init()
//     };
//     let existing = db_service
//         .filter1000(
//             crate::chat::read::KIND_CHAT_READ,
//             |chat_read: &ChatRead| {
//                 chat_read.user_id == body.user_id && chat_read.post_id == body.post_id
//             },
//             &mut found,
//         )
//         .await?;
//     if existing != 0 {
//         return Err("this person already has a read on this post");
//     }
//     let next_id = db_service.next_id().await;
//     let mut chat_read = body;
//     chat_read.id = next_id.id();
//     chat_read.kind = u16::from(crate::chat::read::KIND_CHAT_READ);
//     db_service
//         .create_with_id(unsafe {
//             std::slice::from_raw_parts(
//                 (&chat_read as *const ChatRead) as *const u8,
//                 std::mem::size_of::<ChatRead>(),
//             )
//         })
//         .await?;
//     next_id.commit();
//     chat_read.post_read();
//     Ok(chat_read)
// }
// pub(crate) async fn put_read(
//     db_service: &impl DbService,
//     body: ChatRead,
// ) -> Result<Option<()>, &'static str> {
//     match db_service.id::<ChatRead>(body.id).await? {
//         Some(_) => {
//             let mut chat_read = body;
//             chat_read.kind = u16::from(KIND_CHAT_READ);
//             chat_read.put_read();
//             db_service
//                 .update_with_id(
//                     chat_read.id,
//                     unsafe {
//                         std::slice::from_raw_parts(
//                             (&chat_read as *const ChatRead) as *const u8,
//                             std::mem::size_of::<ChatRead>(),
//                         )
//                     },
//                 )
//                 .await?;
//             Ok(Some(()))
//         }
//         None => Ok(None),
//     }
// }
// pub(crate) async fn patch_read_user_id(
//     db_service: &impl DbService,
//     id: u64,
//     user_id: u64,
// ) -> Result<Option<()>, &'static str> {
//     match db_service.id::<ChatRead>(id).await? {
//         Some(mut chat_read) => {
//             chat_read.user_id = user_id;
//             chat_read.patch_read_user_id();
//             db_service
//                 .update_with_id(
//                     id,
//                     unsafe {
//                         std::slice::from_raw_parts(
//                             (&chat_read as *const ChatRead) as *const u8,
//                             std::mem::size_of::<ChatRead>(),
//                         )
//                     },
//                 )
//                 .await?;
//             Ok(Some(()))
//         }
//         None => Ok(None),
//     }
// }
// pub(crate) async fn patch_read_post_id(
//     db_service: &impl DbService,
//     id: u64,
//     post_id: u64,
// ) -> Result<Option<()>, &'static str> {
//     match db_service.id::<ChatRead>(id).await? {
//         Some(mut chat_read) => {
//             chat_read.post_id = post_id;
//             chat_read.patch_read_post_id();
//             db_service
//                 .update_with_id(
//                     id,
//                     unsafe {
//                         std::slice::from_raw_parts(
//                             (&chat_read as *const ChatRead) as *const u8,
//                             std::mem::size_of::<ChatRead>(),
//                         )
//                     },
//                 )
//                 .await?;
//             Ok(Some(()))
//         }
//         None => Ok(None),
//     }
// }
// pub(crate) async fn patch_read_timestamp(
//     db_service: &impl DbService,
//     user_id: u64,
//     user_type: u8,
//     id: u64,
//     timestamp: u64,
// ) -> Result<Option<()>, &'static str> {
//     match db_service.id::<ChatRead>(id).await? {
//         Some(
//             mut chat_read,
//         ) if chat_read.kind == u16::from(crate::chat::read::KIND_CHAT_READ) => {
//             if user_type == crate::user::list_id::UserListId::USER_TYPE_STAFF
//                 && chat_read.user_id != user_id
//             {
//                 return Err("staff may patch only their own reads");
//             }
//             chat_read.timestamp = timestamp;
//             chat_read.patch_read_timestamp();
//             db_service
//                 .update_with_id(
//                     id,
//                     unsafe {
//                         std::slice::from_raw_parts(
//                             (&chat_read as *const ChatRead) as *const u8,
//                             std::mem::size_of::<ChatRead>(),
//                         )
//                     },
//                 )
//                 .await?;
//             Ok(Some(()))
//         }
//         _ => Ok(None),
//     }
// }
