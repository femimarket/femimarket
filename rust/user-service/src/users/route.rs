use axum::Router;

use crate::commands::serve::AppState;

pub fn route() -> Router<AppState> {
    Router::new()
        .merge(super::post::route::route())
        .merge(super::put::route::route())
        .merge(super::get::route::route())
}
