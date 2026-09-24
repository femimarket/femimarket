use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use axum::Router;

use super::GeoGetGeo;
use crate::commands::serve::AppState;
use crate::geo::list_geo::GeoListGeo;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/get-geo", axum::routing::post(get_geo))
}

#[utoipa::path(
    post,
    path = "/get-geo",
    tag = "geo",
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = OK, body = Vec<u8>, content_type = "application/octet-stream"), (status = BAD_REQUEST, body = String), (status = NOT_FOUND, body = String)),
)]
#[tracing::instrument(skip_all)]
pub(crate) async fn get_geo(
    State(state): State<AppState>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let expected_stride = std::mem::size_of::<GeoGetGeo>();
    if body.len() != expected_stride {
        return Err((StatusCode::BAD_REQUEST, format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len())));
    }
    let geo_get_geo: GeoGetGeo = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const GeoGetGeo) };
    let geo = super::handle::get_geo(state.database.geo_list_geo(), geo_get_geo.country, geo_get_geo.id)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
        .ok_or_else(|| (StatusCode::NOT_FOUND, format!("no postcode {}", String::from_utf8_lossy(&geo_get_geo.id))))?;
    let bytes = unsafe { std::slice::from_raw_parts(&geo as *const GeoListGeo as *const u8, std::mem::size_of::<GeoListGeo>()) };
    Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
}
