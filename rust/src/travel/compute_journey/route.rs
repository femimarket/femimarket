use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::Json;
use axum::Router;

use crate::commands::serve::AppState;
use crate::travel::compute_journey::TravelComputeJourney;
use crate::travel::Travel;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/compute-journey", axum::routing::get(compute_journey))
}

#[utoipa::path(
    get,
    path = "/compute-journey",
    tag = "travel",
    params(TravelComputeJourney),
    responses((status = OK, body = Vec<Travel>), (status = BAD_GATEWAY, body = String)),
)]
#[tracing::instrument(skip_all)]
pub(crate) async fn compute_journey(
    State(state): State<AppState>,
    Query(travel_compute_journey): Query<TravelComputeJourney>,
) -> Result<Json<Vec<Travel>>, (StatusCode, String)> {
    super::handle::compute_journey(&state.motis_url, travel_compute_journey)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, e))
}
