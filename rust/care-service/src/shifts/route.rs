use axum::Router;
use mysql_async::Pool;

pub(crate) fn route() -> Router<Pool> {
    Router::new()
        .merge(super::put::route::route())
        .merge(super::get::route::route())
}
