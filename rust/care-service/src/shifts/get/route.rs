use axum::Router;

use crate::commands::serve::AppState;

pub(crate) fn route() -> Router<AppState> {
    Router::new()
        .merge(super::list::route::route())
        .merge(super::service_user::route::route())
        .merge(super::id::route::route())
        .merge(super::nearby::route::route())
        .merge(super::rota::route::route())
}
