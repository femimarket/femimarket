//! Every person the system knows - usertype says which kind:
//! ServiceUser or CareWorker.

pub mod list_address;
pub mod list_id;
pub mod list_meta;
pub mod list_org;
pub mod list_org_link;
pub mod list_personal;
pub mod route;
pub mod middleware;

use crate::commands::serve::SecurityAddon;

#[derive(utoipa::OpenApi)]
#[openapi(
    info(title = "user-service"),
    servers((url = "https://femi.market/api/user")),
    modifiers(&SecurityAddon),
)]
pub struct ApiDoc;
