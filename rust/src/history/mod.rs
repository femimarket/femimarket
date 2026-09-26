pub mod log;
pub mod route;

use crate::commands::serve::SecurityAddon;

#[derive(utoipa::OpenApi)]
#[openapi(
    info(title = "history-service"),
    servers((url = "https://femi.market/api/history")),
    paths(
        crate::history::log::route::log,
        crate::history::log::route::post_log,
        crate::history::log::route::put_log,
        crate::history::log::route::patch_log_target_id,
        crate::history::log::route::patch_log_root_id,
        crate::history::log::route::patch_log_created_at,
        crate::history::log::route::patch_log_target_kind,
        crate::history::log::route::patch_log_reason,
    ),
    modifiers(&SecurityAddon),
)]
pub struct ApiDoc;
