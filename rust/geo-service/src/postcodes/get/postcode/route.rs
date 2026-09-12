use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use axum::Router;
use matrix_service::users::route::Me;
use std::sync::Arc;
use tokio_postgres::Client;

use crate::country::Country;
use crate::postcodes::Postcode;

pub(crate) fn route() -> Router<Arc<Client>> {
    Router::new().route("/postcodes/{country}/{postcode}", axum::routing::get(postcode))
}

#[utoipa::path(
    get,
    path = "/postcodes/{country}/{postcode}",
    tag = "postcodes",
    params(("country" = Country, Path), ("postcode" = String, Path)),
    responses((status = OK, body = Postcode), (status = UNAUTHORIZED, body = String), (status = NOT_FOUND, body = String)),
    security(("bearer" = [])),
)]
#[tracing::instrument(
    skip_all,
    fields(
        user = tracing::field::Empty,
        status = tracing::field::Empty,
        message = tracing::field::Empty,
    ),
)]
pub(crate) async fn postcode(
    State(client): State<Arc<Client>>,
    me: Me,
    Path((country, postcode)): Path<(Country, String)>,
) -> Result<Json<Postcode>, (StatusCode, String)> {
    let span = tracing::Span::current();
    span.record("user", tracing::field::display(&me.matrix_user.matrix_user_id));
    super::handle::postcode(&client, country, &postcode)
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, error.to_string())
        })?
        .map(|found| {
            span.record("status", 200);
            Json(found)
        })
        .ok_or_else(|| {
            span.record("status", 404).record("message", tracing::field::display(&postcode));
            (StatusCode::NOT_FOUND, format!("no postcode {postcode} in {country}"))
        })
}
