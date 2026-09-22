use axum::Router;

use crate::commands::serve::AppState;

pub fn route() -> Router<AppState> {
    Router::new()
        .merge(super::create::route::route())
        .merge(super::list_post_replies::route::route())
}
