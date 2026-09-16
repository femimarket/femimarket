use axum::Router;

use crate::commands::serve::AppState;

pub(crate) fn route() -> Router<AppState> {
    Router::new()
        .merge(super::service_users::route::route())
        .merge(super::companies::route::route())
        .merge(super::login_anonymously::route::route())
}
