use axum::Router;

use crate::commands::serve::AppState;

pub(crate) fn route() -> Router<AppState> {
    Router::new()
        .merge(super::post_id::route::route())
        .merge(super::event_id::route::route())
}
