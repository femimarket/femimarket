use axum::Router;
use std::sync::Arc;
use tokio_postgres::Client;

pub(crate) fn route() -> Router<Arc<Client>> {
    Router::new().merge(super::postcode::route::route())
}
