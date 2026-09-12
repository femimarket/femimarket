use axum::Router;
use mysql_async::Pool;

pub(crate) fn route() -> Router<Pool> {
    Router::new()
        .merge(super::status::route::route())
        .merge(super::rule::route::route())
}
