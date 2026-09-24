use axum::Router;

use crate::commands::serve::AppState;

pub fn route() -> Router<AppState> {
    Router::new()
        .merge(super::create_post::route::route())
        .merge(super::create_reply::route::route())
        .merge(super::list_post::route::route())
        .merge(super::list_post_reply::route::route())
        .merge(super::list_reply::route::route())
        .merge(super::list_user_post::route::route())
}
