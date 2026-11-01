// use axum::body::Bytes;
// use axum::extract::State;
// use axum::http::StatusCode;
// use axum::Router;
// use axum_extra::headers::authorization::Bearer;
// use axum_extra::headers::Authorization;
// use axum_extra::TypedHeader;
// use crate::commands::serve::AppState;
// use crate::chat::read::ChatRead;
// pub(crate) fn route() -> Router<AppState> {
//     Router::new()
//         .route("/read", axum::routing::get(read).post(post_read).put(put_read))
//         .route("/read/user-id", axum::routing::patch(patch_read_user_id))
//         .route("/read/post-id", axum::routing::patch(patch_read_post_id))
//         .route("/read/timestamp", axum::routing::patch(patch_read_timestamp))
// }
// #[tracing::instrument(
//     skip_all,
//     fields(
//         user = tracing::field::Empty,
//         status = tracing::field::Empty,
//         message = tracing::field::Empty,
//     ),
// )]
// pub(crate) async fn read(
//     State(state): State<AppState>,
//     TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
//     headers: axum::http::HeaderMap,
// ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
//     let span = tracing::Span::current();
//     let mut wanted: ChatRead = unsafe { std::mem::zeroed() };
//     if let Some(filter) = headers.get("filter") {
//         hex::decode_to_slice(
//                 filter.as_bytes(),
//                 unsafe {
//                     std::slice::from_raw_parts_mut(
//                         &mut wanted as *mut ChatRead as *mut u8,
//                         std::mem::size_of::<ChatRead>(),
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
//             (&wanted as *const ChatRead as *const u8).add(8) as *const u64,
//         )
//     };
//     let user_list_id = state
//         .require(
//             bearer.token(),
//             &span,
//             crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT
//                 | crate::user::list_id::UserListId::MASK_USER_TYPE_STAFF,
//             "only management and staff may list reads",
//         )
//         .await?;
//     let mut found: [std::mem::MaybeUninit<ChatRead>; 1000] = unsafe {
//         std::mem::MaybeUninit::uninit().assume_init()
//     };
//     let count = super::handle::read(
//             state.database.as_ref(),
//             user_list_id.id,
//             user_list_id.user_type,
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
//     Ok(
//         axum::response::Response::new(
//             axum::body::Body::from(
//                 unsafe {
//                     std::slice::from_raw_parts(
//                         found.as_ptr() as *const u8,
//                         count * std::mem::size_of::<ChatRead>(),
//                     )
//                 }
//                     .to_vec(),
//             ),
//         ),
//     )
// }
// #[tracing::instrument(
//     skip_all,
//     fields(
//         user = tracing::field::Empty,
//         status = tracing::field::Empty,
//         message = tracing::field::Empty,
//     ),
// )]
// pub(crate) async fn post_read(
//     State(state): State<AppState>,
//     TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
//     body: Bytes,
// ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
//     let span = tracing::Span::current();
//     if body.len() != std::mem::size_of::<ChatRead>() {
//         span.record("status", 400)
//             .record(
//                 "message",
//                 tracing::field::display(
//                     format_args!(
//                         "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride, got {}",
//                         body.len()
//                     ),
//                 ),
//             );
//         return Err((
//             StatusCode::BAD_REQUEST,
//             "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride",
//         ));
//     }
//     let user_list_id = state
//         .require(
//             bearer.token(),
//             &span,
//             crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT
//                 | crate::user::list_id::UserListId::MASK_USER_TYPE_STAFF,
//             "only management and staff may create reads",
//         )
//         .await?;
//     let chat_read = super::handle::post_read(
//             state.database.as_ref(),
//             user_list_id.id,
//             user_list_id.user_type,
//             unsafe { std::ptr::read_unaligned(body.as_ptr() as *const ChatRead) },
//         )
//         .await
//         .map_err(|error| {
//             span.record("status", 500).record("message", error);
//             (StatusCode::INTERNAL_SERVER_ERROR, error)
//         })?;
//     span.record("status", 200);
//     Ok(
//         axum::response::Response::new(
//             axum::body::Body::from(
//                 unsafe {
//                     std::slice::from_raw_parts(
//                         &chat_read as *const ChatRead as *const u8,
//                         std::mem::size_of::<ChatRead>(),
//                     )
//                 }
//                     .to_vec(),
//             ),
//         ),
//     )
// }
// #[tracing::instrument(
//     skip_all,
//     fields(
//         user = tracing::field::Empty,
//         status = tracing::field::Empty,
//         message = tracing::field::Empty,
//     ),
// )]
// pub(crate) async fn put_read(
//     State(state): State<AppState>,
//     TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
//     body: Bytes,
// ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
//     let span = tracing::Span::current();
//     let expected_stride = std::mem::size_of::<ChatRead>();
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
//     let chat_read: ChatRead = unsafe {
//         std::ptr::read_unaligned(body.as_ptr() as *const ChatRead)
//     };
//     state
//         .require(
//             bearer.token(),
//             &span,
//             crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
//             "only management may update reads",
//         )
//         .await?;
//     super::handle::put_read(state.database.as_ref(), chat_read)
//         .await
//         .map_err(|error| {
//             span.record("status", 500).record("message", error);
//             (StatusCode::INTERNAL_SERVER_ERROR, error)
//         })?
//         .ok_or_else(|| {
//             span.record("status", 404)
//                 .record("message", tracing::field::display(&chat_read.id));
//             (StatusCode::NOT_FOUND, "no read")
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
// pub(crate) async fn patch_read_user_id(
//     State(state): State<AppState>,
//     TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
//     body: Bytes,
// ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
//     let span = tracing::Span::current();
//     let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u64>();
//     if body.len() != expected_stride {
//         span.record("status", 400)
//             .record(
//                 "message",
//                 tracing::field::display(
//                     format_args!(
//                         "{} got {}",
//                         "PAYLOAD_SIZE_MISMATCH: Expected exact 16 byte stride", body
//                         .len()
//                     ),
//                 ),
//             );
//         return Err((
//             StatusCode::BAD_REQUEST,
//             "PAYLOAD_SIZE_MISMATCH: Expected exact 16 byte stride",
//         ));
//     }
//     let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
//     let user_id: u64 = unsafe {
//         std::ptr::read_unaligned(
//             body.as_ptr().add(std::mem::size_of::<u64>()) as *const u64,
//         )
//     };
//     state
//         .require(
//             bearer.token(),
//             &span,
//             crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
//             "only management may patch reads",
//         )
//         .await?;
//     super::handle::patch_read_user_id(state.database.as_ref(), id, user_id)
//         .await
//         .map_err(|error| {
//             span.record("status", 500).record("message", error);
//             (StatusCode::INTERNAL_SERVER_ERROR, error)
//         })?
//         .ok_or_else(|| {
//             span.record("status", 404).record("message", tracing::field::display(&id));
//             (StatusCode::NOT_FOUND, "no read")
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
// pub(crate) async fn patch_read_post_id(
//     State(state): State<AppState>,
//     TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
//     body: Bytes,
// ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
//     let span = tracing::Span::current();
//     let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u64>();
//     if body.len() != expected_stride {
//         span.record("status", 400)
//             .record(
//                 "message",
//                 tracing::field::display(
//                     format_args!(
//                         "{} got {}",
//                         "PAYLOAD_SIZE_MISMATCH: Expected exact 16 byte stride", body
//                         .len()
//                     ),
//                 ),
//             );
//         return Err((
//             StatusCode::BAD_REQUEST,
//             "PAYLOAD_SIZE_MISMATCH: Expected exact 16 byte stride",
//         ));
//     }
//     let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
//     let post_id: u64 = unsafe {
//         std::ptr::read_unaligned(
//             body.as_ptr().add(std::mem::size_of::<u64>()) as *const u64,
//         )
//     };
//     state
//         .require(
//             bearer.token(),
//             &span,
//             crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
//             "only management may patch reads",
//         )
//         .await?;
//     super::handle::patch_read_post_id(state.database.as_ref(), id, post_id)
//         .await
//         .map_err(|error| {
//             span.record("status", 500).record("message", error);
//             (StatusCode::INTERNAL_SERVER_ERROR, error)
//         })?
//         .ok_or_else(|| {
//             span.record("status", 404).record("message", tracing::field::display(&id));
//             (StatusCode::NOT_FOUND, "no read")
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
// pub(crate) async fn patch_read_timestamp(
//     State(state): State<AppState>,
//     TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
//     body: Bytes,
// ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
//     let span = tracing::Span::current();
//     if body.len() != std::mem::size_of::<u64>() + std::mem::size_of::<u64>() {
//         span.record("status", 400)
//             .record(
//                 "message",
//                 tracing::field::display(
//                     format_args!(
//                         "PAYLOAD_SIZE_MISMATCH: Expected exact 16 byte stride, got {}",
//                         body.len()
//                     ),
//                 ),
//             );
//         return Err((
//             StatusCode::BAD_REQUEST,
//             "PAYLOAD_SIZE_MISMATCH: Expected exact 16 byte stride",
//         ));
//     }
//     let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
//     let timestamp: u64 = unsafe {
//         std::ptr::read_unaligned(
//             body.as_ptr().add(std::mem::size_of::<u64>()) as *const u64,
//         )
//     };
//     let user_list_id = state
//         .require(
//             bearer.token(),
//             &span,
//             crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT
//                 | crate::user::list_id::UserListId::MASK_USER_TYPE_STAFF,
//             "only management and staff may patch reads",
//         )
//         .await?;
//     super::handle::patch_read_timestamp(
//             state.database.as_ref(),
//             user_list_id.id,
//             user_list_id.user_type,
//             id,
//             timestamp,
//         )
//         .await
//         .map_err(|error| {
//             span.record("status", 500).record("message", error);
//             (StatusCode::INTERNAL_SERVER_ERROR, error)
//         })?
//         .ok_or_else(|| {
//             span.record("status", 404).record("message", tracing::field::display(&id));
//             (StatusCode::NOT_FOUND, "no read")
//         })?;
//     span.record("status", 200);
//     Ok(axum::response::Response::new(axum::body::Body::empty()))
// }
