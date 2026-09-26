use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use axum::Router;

use crate::care::list_nearby_shift::CareListNearbyShift;
use crate::commands::serve::AppState;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/list-nearby-shift", axum::routing::post(list_nearby_shift))
}

#[utoipa::path(
    post,
    path = "/list-nearby-shift",
    tag = "care",
    request_body(content = Vec<u8>, content_type = "application/octet-stream"),
    responses((status = OK, body = String), (status = BAD_REQUEST, body = String)),
)]
#[tracing::instrument(skip_all)]
pub(crate) async fn list_nearby_shift(
    State(state): State<AppState>,
    body: Bytes,
) -> Result<String, (StatusCode, String)> {
    let expected_stride = std::mem::size_of::<CareListNearbyShift>();
    if body.len() != expected_stride {
        return Err((StatusCode::BAD_REQUEST, format!("PAYLOAD_SIZE_MISMATCH: Expected exact {expected_stride} byte stride, got {}", body.len())));
    }
    let care_list_nearby_shift: CareListNearbyShift = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const CareListNearbyShift) };
    let postcode = String::from_utf8_lossy(&care_list_nearby_shift.postcode).trim_end_matches('\0').to_string();
    let travel_url = std::env::var("TRAVEL_URL")
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    super::handle::list_nearby_shift(
        state.database.as_ref(),
        &travel_url,
        &postcode,
        care_list_nearby_shift.min as i32,
        care_list_nearby_shift.max as i32,
    )
    .await
}
