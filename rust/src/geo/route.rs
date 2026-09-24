use axum::Router;

use crate::commands::serve::AppState;

pub fn route() -> Router<AppState> {
    Router::new()
        .merge(super::get_geo::route::route())
        .merge(super::list_geo::route::route())
}
