//! Every person the system knows - usertype says which kind:
//! ServiceUser or CareWorker.

pub mod create_company;
pub mod create_service_user;
pub mod get_me;
pub mod get_user;
pub mod list_address;
pub mod list_candidate;
pub mod list_company;
pub mod list_cred;
pub mod list_id;
pub mod list_meta;
pub mod list_org;
pub mod list_org_link;
pub mod list_personal;
pub mod list_service_user;
pub mod list_staff;
pub mod list_user;
pub mod login_anonymously;
pub mod route;
pub mod update_address;
pub mod update_date_of_birth;
pub mod middleware;

use crate::commands::serve::SecurityAddon;

#[derive(utoipa::OpenApi)]
#[openapi(
    info(title = "user-service"),
    servers((url = "https://femi.market/api/user")),
    paths(
        crate::user::create_service_user::route::create_service_user,
        crate::user::create_company::route::create_company,
        crate::user::login_anonymously::route::login_anonymously,
        crate::user::update_date_of_birth::route::update_date_of_birth,
        crate::user::update_address::route::update_address,
        crate::user::list_candidate::route::list_candidate,
        crate::user::list_company::route::list_company,
        crate::user::list_service_user::route::list_service_user,
        crate::user::list_staff::route::list_staff,
        crate::user::list_user::route::list_user,
        crate::user::list_address::route::list_address,
        crate::user::list_cred::route::list_cred,
        crate::user::list_id::route::list_id,
        crate::user::list_meta::route::list_meta,
        crate::user::list_org::route::list_org,
        crate::user::list_org_link::route::list_org_link,
        crate::user::list_personal::route::list_personal,
        crate::user::get_me::route::get_me,
        crate::user::get_user::route::get_user,
    ),
    modifiers(&SecurityAddon),
)]
pub struct ApiDoc;
