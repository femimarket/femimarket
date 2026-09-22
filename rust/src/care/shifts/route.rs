use axum::Router;

use crate::commands::serve::AppState;

pub(crate) fn route() -> Router<AppState> {
    Router::new()
        .merge(super::update_status::route::route())
        .merge(super::update_rule::route::route())
        .merge(super::list_shifts::route::route())
        .merge(super::list_service_user_shifts::route::route())
        .merge(super::get_shift::route::route())
        .merge(super::list_nearby_shifts::route::route())
        .merge(super::get_rota::route::route())
        .merge(super::get_my_rota::route::route())
}
