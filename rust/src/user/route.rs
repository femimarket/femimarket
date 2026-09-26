use axum::Router;

use crate::commands::serve::AppState;

pub fn route() -> Router<AppState> {
    Router::new()
        .merge(super::list_address::route::route())
        .merge(super::list_id::route::route())
        .merge(super::list_meta::route::route())
        .merge(super::list_org::route::route())
        .merge(super::list_org_link::route::route())
        .merge(super::list_personal::route::route())
        .merge(super::list_user::route::route())
}
