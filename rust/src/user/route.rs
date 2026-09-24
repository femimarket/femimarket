use axum::Router;

use crate::commands::serve::AppState;

pub fn route() -> Router<AppState> {
    Router::new()
        .merge(super::create_service_user::route::route())
        .merge(super::create_company::route::route())
        .merge(super::login_anonymously::route::route())
        .merge(super::update_date_of_birth::route::route())
        .merge(super::update_address::route::route())
        .merge(super::list_user::route::route())
        .merge(super::get_me::route::route())
        .merge(super::list_service_user::route::route())
        .merge(super::list_staff::route::route())
        .merge(super::list_candidate::route::route())
        .merge(super::list_company::route::route())
        .merge(super::list_service_users::route::route())
        .merge(super::list_staffs::route::route())
        .merge(super::list_candidates::route::route())
        .merge(super::list_companies::route::route())
        .merge(super::get_user::route::route())
}
