pub mod log;
pub mod route;

use crate::commands::serve::SecurityAddon;

#[derive(utoipa::OpenApi)]
#[openapi(
    info(title = "history-service"),
    servers((url = "https://femi.market/api/history")),
    paths(
        crate::history::log::route::log,
    ),
    modifiers(&SecurityAddon),
)]
pub struct ApiDoc;
