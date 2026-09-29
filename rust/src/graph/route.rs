use axum::Router;
use crate::commands::serve::AppState;
pub fn route() -> Router<AppState> {
    Router::new()
        .merge(super::list_link::route::route())
        .merge(super::list_group::route::route())
}
