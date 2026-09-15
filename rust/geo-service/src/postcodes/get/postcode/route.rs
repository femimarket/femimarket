use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;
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
    bearer: Option<TypedHeader<Authorization<Bearer>>>,
    Path((country, postcode)): Path<(Country, String)>,
) -> Result<Json<Postcode>, (StatusCode, String)> {
    let span = tracing::Span::current();
    let TypedHeader(Authorization(bearer)) = bearer.ok_or_else(|| {
        span.record("status", 401).record("message", "no bearer token on the request");
        (StatusCode::UNAUTHORIZED, "no bearer token on the request".to_string())
    })?;
    let configuration = user_client::apis::configuration::Configuration {
        bearer_access_token: Some(bearer.token().to_string()),
        ..Default::default()
    };
    let user = user_client::apis::users_api::me(&configuration).await.map_err(|error| {
        span.record("status", 401).record("message", tracing::field::display(&error));
        (StatusCode::UNAUTHORIZED, error.to_string())
    })?;
    span.record("user", tracing::field::display(&user.id));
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
