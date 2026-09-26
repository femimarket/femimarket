pub mod list_body;
pub mod list_post;
pub mod list_reply;
pub mod route;

use crate::commands::serve::SecurityAddon;

#[derive(utoipa::OpenApi)]
#[openapi(
    info(title = "chat-service"),
    servers((url = "https://femi.market/api/chat")),
    paths(
        crate::chat::list_body::route::list_body,
        crate::chat::list_body::route::post_list_body,
        crate::chat::list_body::route::put_list_body,
        crate::chat::list_body::route::patch_list_body_text,
        crate::chat::list_post::route::list_post,
        crate::chat::list_post::route::post_list_post,
        crate::chat::list_post::route::put_list_post,
        crate::chat::list_post::route::patch_list_post_user_id,
        crate::chat::list_post::route::patch_list_post_body_id,
        crate::chat::list_reply::route::list_reply,
        crate::chat::list_reply::route::post_list_reply,
        crate::chat::list_reply::route::put_list_reply,
        crate::chat::list_reply::route::patch_list_reply_post_id,
        crate::chat::list_reply::route::patch_list_reply_user_id,
        crate::chat::list_reply::route::patch_list_reply_body_id,
    ),
    modifiers(&SecurityAddon),
)]
pub struct ApiDoc;
