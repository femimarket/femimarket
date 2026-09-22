pub mod posts;
pub mod replies;

use crate::commands::serve::SecurityAddon;

#[derive(utoipa::OpenApi)]
#[openapi(
    info(title = "chat-service"),
    servers((url = "https://femi.market/api/chat")),
    paths(
        crate::chat::posts::list_user_posts::route::list_user_posts,
        crate::chat::posts::create::route::create,
        crate::chat::replies::list_post_replies::route::list_post_replies,
        crate::chat::replies::create::route::create,
    ),
    modifiers(&SecurityAddon),
)]
pub struct ApiDoc;
