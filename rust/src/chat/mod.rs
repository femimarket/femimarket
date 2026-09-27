pub mod list_body;
pub mod list_post;
pub mod list_reply;
pub mod route;

use crate::commands::serve::SecurityAddon;

#[derive(utoipa::OpenApi)]
#[openapi(
    info(title = "chat-service"),
    servers((url = "https://femi.market/api/chat")),
    modifiers(&SecurityAddon),
)]
pub struct ApiDoc;
