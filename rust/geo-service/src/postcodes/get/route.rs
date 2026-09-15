use axum::Router;

use crate::commands::serve::AppState;

pub(crate) fn route() -> Router<AppState> {
    Router::new().merge(super::postcode::route::route())
}
