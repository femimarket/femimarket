use axum::Router;
use mysql_async::Pool;

pub(crate) fn route() -> Router<Pool> {
    Router::new()
        .merge(super::service_users::route::route())
        .merge(super::companies::route::route())
        .merge(super::login_anonymously::route::route())
}
