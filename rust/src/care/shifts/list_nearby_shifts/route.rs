use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Router;

use crate::commands::serve::AppState;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/shifts/list-nearby-shifts/{postcode}/{min}/{max}", axum::routing::get(list_nearby_shifts))
}

#[utoipa::path(
    get,
    path = "/shifts/list-nearby-shifts/{postcode}/{min}/{max}",
    tag = "shifts",
    params(("postcode" = String, Path), ("min" = i32, Path), ("max" = i32, Path)),
    responses((status = OK, body = String)),
)]
#[tracing::instrument(skip_all)]
pub(crate) async fn list_nearby_shifts(
    State(state): State<AppState>,
    Path((postcode, min, max)): Path<(String, i32, i32)>,
) -> Result<String, (StatusCode, String)> {
    let travel_url = std::env::var("TRAVEL_URL")
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    super::handle::list_nearby_shifts(state.database.care_list_shift(), &travel_url, &postcode, min, max).await
}
