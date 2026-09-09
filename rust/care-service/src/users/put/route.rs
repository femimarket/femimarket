use axum::Router;
use mysql_async::Pool;

pub(crate) fn route() -> Router<Pool> {
    Router::new()
        .merge(super::id::route::route())
        .merge(super::date_of_birth::route::route())
        .merge(super::address::route::route())
}
