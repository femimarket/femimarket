use axum::Router;
use mysql_async::Pool;

pub(crate) fn route() -> Router<Pool> {
    Router::new()
        .merge(super::list::route::route())
        .merge(super::me::route::route())
        .merge(super::service_users::route::route())
        .merge(super::staffs::route::route())
        .merge(super::candidates::route::route())
        .merge(super::companies::route::route())
        .merge(super::id::route::route())
        .merge(super::matrix_id::route::route())
}
