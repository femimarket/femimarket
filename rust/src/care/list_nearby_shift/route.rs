use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use crate::care::list_nearby_shift::CareListNearbyShiftDto;
use axum::Router;
use crate::commands::serve::AppState;
pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/list-nearby-shift", axum::routing::post(list_nearby_shift))
}
#[tracing::instrument(
    skip_all,
    fields(status = tracing::field::Empty, message = tracing::field::Empty),
)]
pub(crate) async fn list_nearby_shift(
    State(state): State<AppState>,
    body: Bytes,
) -> Result<String, (StatusCode, &'static str)> {
    let span = tracing::Span::current();
    if body.len() != 64 {
        span.record("status", 400)
            .record(
                "message",
                tracing::field::display(
                    format_args!(
                        "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride, got {}",
                        body.len()
                    ),
                ),
            );
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride",
        ));
    }
    let care_list_nearby_shift_dto: CareListNearbyShiftDto = unsafe {
        std::ptr::read_unaligned(body.as_ptr() as *const CareListNearbyShiftDto)
    };
    let postcode = String::from_utf8_lossy(&care_list_nearby_shift_dto.postcode)
        .trim_end_matches('\0')
        .to_string();
    let travel_url = std::env::var("TRAVEL_URL")
        .map_err(|error| {
            span.record("status", 500)
                .record("message", tracing::field::display(&error));
            (StatusCode::INTERNAL_SERVER_ERROR, "TRAVEL_URL is not set")
        })?;
    super::handle::list_nearby_shift(
            state.database.as_ref(),
            &travel_url,
            &postcode,
            care_list_nearby_shift_dto.min as i32,
            care_list_nearby_shift_dto.max as i32,
        )
        .await
        .map_err(|error| {
            span.record("status", 500).record("message", error);
            (StatusCode::INTERNAL_SERVER_ERROR, error)
        })
}
