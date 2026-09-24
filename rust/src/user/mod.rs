//! Every person the system knows - usertype says which kind:
//! ServiceUser or CareWorker.

pub mod create_company;
pub mod create_service_user;
pub mod get_me;
pub mod get_user;
pub mod list_candidate;
pub mod list_candidates;
pub mod list_companies;
pub mod list_company;
pub mod list_service_user;
pub mod list_service_users;
pub mod list_staff;
pub mod list_staffs;
pub mod list_user;
pub mod login_anonymously;
pub mod route;
pub mod update_address;
pub mod update_date_of_birth;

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
        crate::user::get_me::route::get_me,
        crate::user::list_service_users::route::list_service_users,
        crate::user::list_staffs::route::list_staffs,
        crate::user::list_candidates::route::list_candidates,
        crate::user::list_companies::route::list_companies,
        crate::user::get_user::route::get_user,
    ),
    modifiers(&SecurityAddon),
)]
pub struct ApiDoc;
