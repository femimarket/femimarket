pub mod create_post;
pub mod create_reply;
pub mod list_post;
pub mod list_post_reply;
pub mod list_reply;
pub mod list_user_post;
pub mod route;

use crate::commands::serve::SecurityAddon;

#[derive(utoipa::OpenApi)]
#[openapi(
    info(title = "chat-service"),
    servers((url = "https://femi.market/api/chat")),
    paths(
        crate::chat::create_post::route::create_post,
        crate::chat::create_reply::route::create_reply,
        crate::chat::list_post::route::list_post,
        crate::chat::list_post_reply::route::list_post_reply,
        crate::chat::list_reply::route::list_reply,
        crate::chat::list_user_post::route::list_user_post,
    ),
    modifiers(&SecurityAddon),
)]
pub struct ApiDoc;
