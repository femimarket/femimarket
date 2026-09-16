use axum::Router;

use crate::commands::serve::AppState;

pub(crate) fn route() -> Router<AppState> {
    Router::new()
        .merge(super::id::route::route())
        .merge(super::date_of_birth::route::route())
        .merge(super::address::route::route())
}
