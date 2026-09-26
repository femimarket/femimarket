use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Router;

use crate::commands::serve::AppState;
use crate::geo::list_geo::GeoListGeo;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/get-geo/{country}/{postcode}", axum::routing::get(get_geo))
}

#[utoipa::path(
    get,
    path = "/get-geo/{country}/{postcode}",
    tag = "geo",
    params(("country" = String, Path), ("postcode" = String, Path)),
    responses((status = OK, body = Vec<u8>, content_type = "application/octet-stream"), (status = BAD_REQUEST, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(skip_all)]
pub(crate) async fn get_geo(
    State(state): State<AppState>,
    Path((country_text, postcode_text)): Path<(String, String)>,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let mut country = [0u8; 2];
    if country_text.len() != country.len() {
        return Err((StatusCode::BAD_REQUEST, format!("country is {} bytes, not {}", country_text.len(), country.len())));
    }
    country.copy_from_slice(country_text.as_bytes());
    let mut postcode = [0u8; 10];
    if postcode_text.len() > postcode.len() {
        return Err((StatusCode::BAD_REQUEST, format!("postcode is {} bytes, more than {}", postcode_text.len(), postcode.len())));
    }
    postcode[..postcode_text.len()].copy_from_slice(postcode_text.as_bytes());
    let geo = super::handle::get_geo(state.database.as_ref(), country, postcode)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or_else(|| (StatusCode::NOT_FOUND, format!("no postcode {postcode_text}")))?;
    let bytes = unsafe { std::slice::from_raw_parts(&geo as *const GeoListGeo as *const u8, std::mem::size_of::<GeoListGeo>()) };
    Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
}
