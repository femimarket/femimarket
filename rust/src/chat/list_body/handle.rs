// use crate::db_service::DbService;
// use crate::id_service::IdService;
// use crate::chat::list_body::{ChatListBody, KIND_CHAT_LIST_BODY};
// pub(crate) async fn list_body(
//     db_service: &impl DbService,
//     wanted: &ChatListBody,
//     ops: u64,
//     found: &mut [std::mem::MaybeUninit<ChatListBody>; 1000],
// ) -> Result<usize, &'static str> {
//     let count = db_service
//         .filter1000(
//             KIND_CHAT_LIST_BODY,
//             |chat_list_body: &ChatListBody| {
//                 chat_list_body.passes_filter(wanted, ops)
//             },
//             found,
//         )
//         .await?;
//     found[..count]
//         .iter_mut()
//         .for_each(|chat_list_body| {
//             unsafe { chat_list_body.assume_init_mut() }.list_body()
//         });
//     Ok(count)
// }
// pub(crate) async fn post_list_body(
//     db_service: &(impl DbService + IdService),
//     body: ChatListBody,
// ) -> Result<ChatListBody, &'static str> {
//     let next_id = db_service.next_id().await;
//     let mut chat_list_body = body;
//     chat_list_body.id = next_id.id();
//     chat_list_body.kind = u16::from(KIND_CHAT_LIST_BODY);
//     db_service
//         .create_with_id(unsafe {
//             std::slice::from_raw_parts(
//                 (&chat_list_body as *const ChatListBody) as *const u8,
//                 std::mem::size_of::<ChatListBody>(),
//             )
//         })
//         .await?;
//     next_id.commit();
//     chat_list_body.post_list_body();
//     Ok(chat_list_body)
// }
// pub(crate) async fn put_list_body(
//     db_service: &impl DbService,
//     body: ChatListBody,
// ) -> Result<Option<()>, &'static str> {
//     match db_service.id::<ChatListBody>(body.id).await? {
//         Some(_) => {
//             let mut chat_list_body = body;
//             chat_list_body.kind = u16::from(KIND_CHAT_LIST_BODY);
//             chat_list_body.put_list_body();
//             db_service
//                 .update_with_id(
//                     chat_list_body.id,
//                     unsafe {
//                         std::slice::from_raw_parts(
//                             (&chat_list_body as *const ChatListBody) as *const u8,
//                             std::mem::size_of::<ChatListBody>(),
//                         )
//                     },
//                 )
//                 .await?;
//             Ok(Some(()))
//         }
//         None => Ok(None),
//     }
// }
// pub(crate) async fn patch_list_body_text(
//     db_service: &impl DbService,
//     id: u64,
//     text: [u8; 40],
// ) -> Result<Option<()>, &'static str> {
//     match db_service.id::<ChatListBody>(id).await? {
//         Some(mut chat_list_body) => {
//             chat_list_body.text = text;
//             chat_list_body.patch_list_body_text();
//             db_service
//                 .update_with_id(
//                     id,
//                     unsafe {
//                         std::slice::from_raw_parts(
//                             (&chat_list_body as *const ChatListBody) as *const u8,
//                             std::mem::size_of::<ChatListBody>(),
//                         )
//                     },
//                 )
//                 .await?;
//             Ok(Some(()))
//         }
//         None => Ok(None),
//     }
// }
