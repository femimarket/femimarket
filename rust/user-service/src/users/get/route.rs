use axum::Router;

use crate::commands::serve::AppState;

pub(crate) fn route() -> Router<AppState> {
    Router::new()
        .merge(super::list::route::route())
        .merge(super::me::route::route())
        .merge(super::service_users::route::route())
        .merge(super::staffs::route::route())
        .merge(super::candidates::route::route())
        .merge(super::companies::route::route())
        .merge(super::id::route::route())
}
