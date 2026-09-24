use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use axum::Router;

use crate::commands::serve::AppState;
use crate::travel::compute_journey::TravelComputeJourney;
use crate::travel::Travel;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/compute-journey", axum::routing::post(compute_journey))
}

#[utoipa::path(
    post,
    path = "/compute-journey",
    tag = "travel",
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = OK, body = Vec<u8>, content_type = "application/octet-stream"), (status = BAD_REQUEST, body = String), (status = BAD_GATEWAY, body = String)),
)]
#[tracing::instrument(skip_all)]
pub(crate) async fn compute_journey(
    State(state): State<AppState>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, String)> {
    let expected_stride = std::mem::size_of::<TravelComputeJourney>();
    if body.len() != expected_stride {
        return Err((StatusCode::BAD_REQUEST, format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len())));
    }
    let travel_compute_journey: TravelComputeJourney = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const TravelComputeJourney) };
    let travels = super::handle::compute_journey(&state.motis_url, travel_compute_journey)
        .await
        .map_err(|e| (StatusCode::BAD_GATEWAY, e))?;
    let bytes = unsafe { std::slice::from_raw_parts(travels.as_ptr() as *const u8, travels.len() * std::mem::size_of::<Travel>()) };
    Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
}
