use axum::body::Bytes;
use axum::extract::State;
use axum::http::StatusCode;
use crate::travel::compute_journey::TravelComputeJourneyDto;
use axum::Router;
use crate::commands::serve::AppState;
pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/compute-journey", axum::routing::post(compute_journey))
}
#[tracing::instrument(
    skip_all,
    fields(status = tracing::field::Empty, message = tracing::field::Empty),
)]
pub(crate) async fn compute_journey(
    State(state): State<AppState>,
    body: Bytes,
) -> Result<axum::response::Response, (StatusCode, &'static str)> {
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
    let travel_compute_journey_dto: TravelComputeJourneyDto = unsafe {
        std::ptr::read_unaligned(body.as_ptr() as *const TravelComputeJourneyDto)
    };
    let travels = super::handle::compute_journey(
            &state.motis_url,
            travel_compute_journey_dto,
        )
        .await
        .map_err(|error| {
            span.record("status", 502).record("message", error);
            (StatusCode::BAD_GATEWAY, error)
        })?;
    let bytes = unsafe {
        std::slice::from_raw_parts(travels.as_ptr() as *const u8, travels.len() * 64)
    };
    Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())))
}
