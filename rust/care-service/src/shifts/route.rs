use axum::Router;

use crate::commands::serve::AppState;

pub(crate) fn route() -> Router<AppState> {
    Router::new()
        .merge(super::put::route::route())
        .merge(super::get::route::route())
}
