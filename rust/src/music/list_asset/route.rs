// use axum::extract::Multipart;
// use axum::body::Bytes;
// use axum::extract::State;
// use axum::http::{HeaderMap, StatusCode};
// use axum::Router;
// use axum_extra::headers::authorization::Bearer;
// use axum_extra::headers::Authorization;
// use axum_extra::TypedHeader;
// use crate::commands::serve::AppState;
// use crate::music::list_asset::MusicListAsset;
// pub(crate) fn route() -> Router<AppState> {
//     Router::new()
//         .route(
//             "/list-asset",
//             axum::routing::get(list_asset).post(post_list_asset).put(put_list_asset),
//         )
//         .route("/list-asset/user-id", axum::routing::patch(patch_list_asset_user_id))
//         .route(
//             "/list-asset/asset-type",
//             axum::routing::patch(patch_list_asset_asset_type),
//         )
//         .route("/list-asset/name", axum::routing::patch(patch_list_asset_name))
// }
// #[tracing::instrument(
//     skip_all,
//     fields(
//         user = tracing::field::Empty,
//         status = tracing::field::Empty,
//         message = tracing::field::Empty,
//     ),
// )]
// pub(crate) async fn list_asset(
//     State(state): State<AppState>,
//     TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
//     headers: HeaderMap,
// ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
//     let span = tracing::Span::current();
//     let mut wanted: MusicListAsset = unsafe { std::mem::zeroed() };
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
//                         &mut wanted as *mut MusicListAsset as *mut u8,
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
//             (&wanted as *const MusicListAsset as *const u8).add(8) as *const u64,
//         )
//     };
//     crate::user::middleware::require(
//             state.database.as_ref(),
//             bearer.token(),
//             &span,
//             crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
//             "only management may list assets",
//         )
//         .await?;
//     let mut found: [std::mem::MaybeUninit<MusicListAsset>; 1000] = unsafe {
//         std::mem::MaybeUninit::uninit().assume_init()
//     };
//     let count = super::handle::list_asset(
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
//             count * std::mem::size_of::<MusicListAsset>(),
//         )
//     };
//     Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
// }
// #[tracing::instrument(
//     skip_all,
//     fields(
//         user = tracing::field::Empty,
//         file = tracing::field::Empty,
//         status = tracing::field::Empty,
//         message = tracing::field::Empty,
//     ),
// )]
// pub(crate) async fn post_list_asset(
//     State(state): State<AppState>,
//     TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
//     mut multipart: Multipart,
// ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
//     use futures::TryStreamExt;
//     use tokio::io::AsyncReadExt;
//     let span = tracing::Span::current();
//     let user_list_id = crate::user::middleware::require(
//             state.database.as_ref(),
//             bearer.token(),
//             &span,
//             crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
//             "only management may create assets",
//         )
//         .await?;
//     while let Ok(Some(field)) = multipart.next_field().await {
//         if field.name() == Some("file") {
//             let file_name = field
//                 .file_name()
//                 .ok_or_else(|| {
//                     span.record("status", 400)
//                         .record("message", "the 'file' part has no filename");
//                     (StatusCode::BAD_REQUEST, "the 'file' part has no filename")
//                 })?;
//             span.record("file", tracing::field::display(file_name));
//             let mut name = [0u8; 16];
//             name.get_mut(..file_name.len())
//                 .ok_or_else(|| {
//                     span.record("status", 400)
//                         .record("message", "the filename is longer than 16 bytes");
//                     (StatusCode::BAD_REQUEST, "the filename is longer than 16 bytes")
//                 })?
//                 .copy_from_slice(file_name.as_bytes());
//             let mut reader = tokio_util::io::StreamReader::new(
//                 field.map_err(std::io::Error::other),
//             );
//             let mut head = Vec::new();
//             (&mut reader)
//                 .take(8192)
//                 .read_to_end(&mut head)
//                 .await
//                 .map_err(|error| {
//                     span.record("status", 400)
//                         .record("message", tracing::field::display(&error));
//                     (StatusCode::BAD_REQUEST, "the 'file' part could not be read")
//                 })?;
//             let asset_type = match infer::get(&head).map(|kind| kind.matcher_type()) {
//                 Some(infer::MatcherType::Audio) => MusicListAsset::ASSET_TYPE_AUDIO,
//                 Some(infer::MatcherType::Image) => MusicListAsset::ASSET_TYPE_IMAGE,
//                 Some(infer::MatcherType::Video) => MusicListAsset::ASSET_TYPE_VIDEO,
//                 _ => {
//                     span.record("status", 400)
//                         .record("message", "the file is not audio, image or video");
//                     return Err((
//                         StatusCode::BAD_REQUEST,
//                         "the file is not audio, image or video",
//                     ));
//                 }
//             };
//             let asset = super::handle::post_list_asset(
//                     state.database.as_ref(),
//                     &state.media_dir,
//                     user_list_id.id,
//                     asset_type,
//                     name,
//                     head.as_slice().chain(reader),
//                 )
//                 .await
//                 .map_err(|error| {
//                     span.record("status", 500).record("message", error);
//                     (StatusCode::INTERNAL_SERVER_ERROR, error)
//                 })?;
//             span.record("status", 200);
//             let bytes = unsafe {
//                 std::slice::from_raw_parts(
//                     &asset as *const MusicListAsset as *const u8,
//                     64,
//                 )
//             };
//             return Ok(
//                 axum::response::Response::new(axum::body::Body::from(bytes.to_vec())),
//             );
//         }
//     }
//     span.record("status", 400).record("message", "no 'file' field in the form");
//     Err((StatusCode::BAD_REQUEST, "no 'file' field in the form"))
// }
// #[tracing::instrument(
//     skip_all,
//     fields(
//         user = tracing::field::Empty,
//         status = tracing::field::Empty,
//         message = tracing::field::Empty,
//     ),
// )]
// pub(crate) async fn put_list_asset(
//     State(state): State<AppState>,
//     TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
//     body: Bytes,
// ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
//     let span = tracing::Span::current();
//     let expected_stride = std::mem::size_of::<MusicListAsset>();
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
//     let music_list_asset: MusicListAsset = unsafe {
//         std::ptr::read_unaligned(body.as_ptr() as *const MusicListAsset)
//     };
//     crate::user::middleware::require(
//             state.database.as_ref(),
//             bearer.token(),
//             &span,
//             crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
//             "only management may update assets",
//         )
//         .await?;
//     super::handle::put_list_asset(state.database.as_ref(), music_list_asset)
//         .await
//         .map_err(|error| {
//             span.record("status", 500).record("message", error);
//             (StatusCode::INTERNAL_SERVER_ERROR, error)
//         })?
//         .ok_or_else(|| {
//             span.record("status", 404)
//                 .record("message", tracing::field::display(&music_list_asset.id));
//             (StatusCode::NOT_FOUND, "no asset")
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
// pub(crate) async fn patch_list_asset_user_id(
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
//     crate::user::middleware::require(
//             state.database.as_ref(),
//             bearer.token(),
//             &span,
//             crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
//             "only management may patch assets",
//         )
//         .await?;
//     super::handle::patch_list_asset_user_id(state.database.as_ref(), id, user_id)
//         .await
//         .map_err(|error| {
//             span.record("status", 500).record("message", error);
//             (StatusCode::INTERNAL_SERVER_ERROR, error)
//         })?
//         .ok_or_else(|| {
//             span.record("status", 404).record("message", tracing::field::display(&id));
//             (StatusCode::NOT_FOUND, "no asset")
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
// pub(crate) async fn patch_list_asset_asset_type(
//     State(state): State<AppState>,
//     TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
//     body: Bytes,
// ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
//     let span = tracing::Span::current();
//     let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<u8>();
//     if body.len() != expected_stride {
//         span.record("status", 400)
//             .record(
//                 "message",
//                 tracing::field::display(
//                     format_args!(
//                         "{} got {}",
//                         "PAYLOAD_SIZE_MISMATCH: Expected exact 9 byte stride", body.len()
//                     ),
//                 ),
//             );
//         return Err((
//             StatusCode::BAD_REQUEST,
//             "PAYLOAD_SIZE_MISMATCH: Expected exact 9 byte stride",
//         ));
//     }
//     let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
//     let asset_type: u8 = unsafe {
//         std::ptr::read_unaligned(
//             body.as_ptr().add(std::mem::size_of::<u64>()) as *const u8,
//         )
//     };
//     crate::user::middleware::require(
//             state.database.as_ref(),
//             bearer.token(),
//             &span,
//             crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
//             "only management may patch assets",
//         )
//         .await?;
//     super::handle::patch_list_asset_asset_type(state.database.as_ref(), id, asset_type)
//         .await
//         .map_err(|error| {
//             span.record("status", 500).record("message", error);
//             (StatusCode::INTERNAL_SERVER_ERROR, error)
//         })?
//         .ok_or_else(|| {
//             span.record("status", 404).record("message", tracing::field::display(&id));
//             (StatusCode::NOT_FOUND, "no asset")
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
// pub(crate) async fn patch_list_asset_name(
//     State(state): State<AppState>,
//     TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
//     body: Bytes,
// ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
//     let span = tracing::Span::current();
//     let expected_stride = std::mem::size_of::<u64>() + std::mem::size_of::<[u8; 16]>();
//     if body.len() != expected_stride {
//         span.record("status", 400)
//             .record(
//                 "message",
//                 tracing::field::display(
//                     format_args!(
//                         "{} got {}",
//                         "PAYLOAD_SIZE_MISMATCH: Expected exact 24 byte stride", body
//                         .len()
//                     ),
//                 ),
//             );
//         return Err((
//             StatusCode::BAD_REQUEST,
//             "PAYLOAD_SIZE_MISMATCH: Expected exact 24 byte stride",
//         ));
//     }
//     let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
//     let name: [u8; 16] = unsafe {
//         std::ptr::read_unaligned(
//             body.as_ptr().add(std::mem::size_of::<u64>()) as *const [u8; 16],
//         )
//     };
//     crate::user::middleware::require(
//             state.database.as_ref(),
//             bearer.token(),
//             &span,
//             crate::user::list_id::UserListId::MASK_USER_TYPE_MANAGEMENT,
//             "only management may patch assets",
//         )
//         .await?;
//     super::handle::patch_list_asset_name(state.database.as_ref(), id, name)
//         .await
//         .map_err(|error| {
//             span.record("status", 500).record("message", error);
//             (StatusCode::INTERNAL_SERVER_ERROR, error)
//         })?
//         .ok_or_else(|| {
//             span.record("status", 404).record("message", tracing::field::display(&id));
//             (StatusCode::NOT_FOUND, "no asset")
//         })?;
//     span.record("status", 200);
//     Ok(axum::response::Response::new(axum::body::Body::empty()))
// }
