use axum::Router;

use crate::commands::serve::AppState;

pub fn route() -> Router<AppState> {
    Router::new()
        .merge(super::list_body::route::route())
        .merge(super::list_post::route::route())
        .merge(super::list_reply::route::route())
}
