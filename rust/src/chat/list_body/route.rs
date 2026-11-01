// use axum::body::Bytes;
// use axum::extract::State;
// use axum::http::{HeaderMap, StatusCode};
// use axum::Router;
// use axum_extra::headers::authorization::Bearer;
// use axum_extra::headers::Authorization;
// use axum_extra::TypedHeader;
// use crate::commands::serve::AppState;
// use crate::chat::list_body::ChatListBody;
// pub(crate) fn route() -> Router<AppState> {
//     Router::new()
//         .route(
//             "/list-body",
//             axum::routing::get(list_body).post(post_list_body).put(put_list_body),
//         )
//         .route("/list-body/text", axum::routing::patch(patch_list_body_text))
// }
// #[tracing::instrument(
//     skip_all,
//     fields(
//         user = tracing::field::Empty,
//         status = tracing::field::Empty,
//         message = tracing::field::Empty,
//     ),
// )]
// pub(crate) async fn list_body(
//     State(state): State<AppState>,
//     TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
//     headers: HeaderMap,
// ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
//     let span = tracing::Span::current();
//     let mut wanted: ChatListBody = unsafe { std::mem::zeroed() };
//     if let Some(filter) = headers.get("filter") {
//         if filter.len() != 128 {
//             span.record("status", 400)
//                 .record(
//                     "message",
//                     tracing::field::display(
//                         format_args!(
//                             "{} got {}",
//                             "FILTER_SIZE_MISMATCH: Expected exact 128 hex characters",
//                             filter.len()
//                         ),
//                     ),
//                 );
//             return Err((
//                 StatusCode::BAD_REQUEST,
//                 "FILTER_SIZE_MISMATCH: Expected exact 128 hex characters",
//             ));
//         }
//         hex::decode_to_slice(
//                 filter.as_bytes(),
//                 unsafe {
//                     std::slice::from_raw_parts_mut(
//                         &mut wanted as *mut ChatListBody as *mut u8,
//                         64,
//                     )
//                 },
//             )
//             .map_err(|error| {
//                 span.record("status", 400)
//                     .record("message", tracing::field::display(&error));
//                 (StatusCode::BAD_REQUEST, "FILTER_NOT_HEX")
//             })?;
//     }
//     let ops: u64 = unsafe {
//         std::ptr::read_unaligned(
//             (&wanted as *const ChatListBody as *const u8).add(8) as *const u64,
//         )
//     };
//     crate::user::middleware::require(
//             state.database.as_ref(),
//             bearer.token(),
//             &span,
//             crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
//             "only management may list bodies",
//         )
//         .await?;
//     let mut found: [std::mem::MaybeUninit<ChatListBody>; 1000] = unsafe {
//         std::mem::MaybeUninit::uninit().assume_init()
//     };
//     let count = super::handle::list_body(
//             state.database.as_ref(),
//             &wanted,
//             ops,
//             &mut found,
//         )
//         .await
//         .map_err(|error| {
//             span.record("status", 500).record("message", error);
//             (StatusCode::INTERNAL_SERVER_ERROR, error)
//         })?;
//     span.record("status", 200);
//     let bytes = unsafe {
//         std::slice::from_raw_parts(
//             found.as_ptr() as *const u8,
//             count * std::mem::size_of::<ChatListBody>(),
//         )
//     };
//     Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
// }
// #[tracing::instrument(
//     skip_all,
//     fields(
//         user = tracing::field::Empty,
//         status = tracing::field::Empty,
//         message = tracing::field::Empty,
//     ),
// )]
// pub(crate) async fn post_list_body(
//     State(state): State<AppState>,
//     TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
//     body: Bytes,
// ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
//     let span = tracing::Span::current();
//     let expected_stride = std::mem::size_of::<ChatListBody>();
//     if body.len() != expected_stride {
//         span.record("status", 400)
//             .record(
//                 "message",
//                 tracing::field::display(
//                     format_args!(
//                         "{} got {}",
//                         "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride", body
//                         .len()
//                     ),
//                 ),
//             );
//         return Err((
//             StatusCode::BAD_REQUEST,
//             "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride",
//         ));
//     }
//     crate::user::middleware::require(
//             state.database.as_ref(),
//             bearer.token(),
//             &span,
//             crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
//             "only management may create bodies",
//         )
//         .await?;
//     let chat_list_body = super::handle::post_list_body(
//             state.database.as_ref(),
//             unsafe { std::ptr::read_unaligned(body.as_ptr() as *const ChatListBody) },
//         )
//         .await
//         .map_err(|error| {
//             span.record("status", 500).record("message", error);
//             (StatusCode::INTERNAL_SERVER_ERROR, error)
//         })?;
//     span.record("status", 200);
//     let bytes = unsafe {
//         std::slice::from_raw_parts(
//             &chat_list_body as *const ChatListBody as *const u8,
//             std::mem::size_of::<ChatListBody>(),
//         )
//     };
//     Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
// }
// #[tracing::instrument(
//     skip_all,
//     fields(
//         user = tracing::field::Empty,
//         status = tracing::field::Empty,
//         message = tracing::field::Empty,
//     ),
// )]
// pub(crate) async fn put_list_body(
//     State(state): State<AppState>,
//     TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
//     body: Bytes,
// ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
//     let span = tracing::Span::current();
//     let expected_stride = std::mem::size_of::<ChatListBody>();
//     if body.len() != expected_stride {
//         span.record("status", 400)
//             .record(
//                 "message",
//                 tracing::field::display(
//                     format_args!(
//                         "{} got {}",
//                         "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride", body
//                         .len()
//                     ),
//                 ),
//             );
//         return Err((
//             StatusCode::BAD_REQUEST,
//             "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride",
//         ));
//     }
//     let chat_list_body: ChatListBody = unsafe {
//         std::ptr::read_unaligned(body.as_ptr() as *const ChatListBody)
//     };
//     crate::user::middleware::require(
//             state.database.as_ref(),
//             bearer.token(),
//             &span,
//             crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
//             "only management may update bodies",
//         )
//         .await?;
//     super::handle::put_list_body(state.database.as_ref(), chat_list_body)
//         .await
//         .map_err(|error| {
//             span.record("status", 500).record("message", error);
//             (StatusCode::INTERNAL_SERVER_ERROR, error)
//         })?
//         .ok_or_else(|| {
//             span.record("status", 404)
//                 .record("message", tracing::field::display(&chat_list_body.id));
//             (StatusCode::NOT_FOUND, "no body")
//         })?;
//     span.record("status", 200);
//     Ok(axum::response::Response::new(axum::body::Body::empty()))
// }
// #[tracing::instrument(
//     skip_all,
//     fields(
//         user = tracing::field::Empty,
//         status = tracing::field::Empty,
//         message = tracing::field::Empty,
//     ),
// )]
// pub(crate) async fn patch_list_body_text(
//     State(state): State<AppState>,
//     TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
//     body: Bytes,
// ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
//     let span = tracing::Span::current();
//     let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<[u8; 40]>();
//     if body.len() != expected_stride {
//         span.record("status", 400)
//             .record(
//                 "message",
//                 tracing::field::display(
//                     format_args!(
//                         "{} got {}",
//                         "PAYLOAD_SIZE_MISMATCH: Expected exact 48 byte stride", body
//                         .len()
//                     ),
//                 ),
//             );
//         return Err((
//             StatusCode::BAD_REQUEST,
//             "PAYLOAD_SIZE_MISMATCH: Expected exact 48 byte stride",
//         ));
//     }
//     let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
//     let text: [u8; 40] = unsafe {
//         std::ptr::read_unaligned(
//             body.as_ptr().add(std::mem::size_of::<u64>()) as *const [u8; 40],
//         )
//     };
//     crate::user::middleware::require(
//             state.database.as_ref(),
//             bearer.token(),
//             &span,
//             crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
//             "only management may patch bodies",
//         )
//         .await?;
//     super::handle::patch_list_body_text(state.database.as_ref(), id, text)
//         .await
//         .map_err(|error| {
//             span.record("status", 500).record("message", error);
//             (StatusCode::INTERNAL_SERVER_ERROR, error)
//         })?
//         .ok_or_else(|| {
//             span.record("status", 404).record("message", tracing::field::display(&id));
//             (StatusCode::NOT_FOUND, "no body")
//         })?;
//     span.record("status", 200);
//     Ok(axum::response::Response::new(axum::body::Body::empty()))
// }
