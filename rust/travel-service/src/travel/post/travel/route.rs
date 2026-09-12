use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use axum::Router;

use crate::commands::serve::AppState;
use crate::travel::post::travel::TravelPostTravel;
use crate::travel::Travel;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/travel", axum::routing::post(travel))
}

#[utoipa::path(
    post,
    path = "/travel",
    tag = "travel",
    request_body = TravelPostTravel,
    responses((status = OK, body = Vec<Travel>), (status = BAD_GATEWAY, body = String)),
)]
#[tracing::instrument(skip_all)]
pub(crate) async fn travel(
    State(state): State<AppState>,
    Json(body): Json<TravelPostTravel>,
) -> Result<Json<Vec<Travel>>, (StatusCode, String)> {
    super::handle::travel(&state.motis_url, body)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::BAD_GATEWAY, e))
}
