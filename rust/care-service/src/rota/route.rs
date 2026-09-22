use axum::Router;

use crate::commands::serve::AppState;

pub(crate) fn route() -> Router<AppState> {
    Router::new()
        .merge(super::create::route::route())
        .merge(super::solve::route::route())
        .merge(super::assign_shifts::route::route())
}
