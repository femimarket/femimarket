use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use axum::Router;

use super::handle::PublicShift;
use crate::commands::serve::AppState;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/shifts/list-shifts", axum::routing::get(list_shifts))
}

#[utoipa::path(get, path = "/shifts/list-shifts", tag = "shifts", responses((status = OK, body = Vec<PublicShift>)))]
#[tracing::instrument(skip_all)]
pub(crate) async fn list_shifts(
    State(state): State<AppState>,
) -> Result<Json<Vec<PublicShift>>, (StatusCode, String)> {
    super::handle::list_shifts(state.database.care_list_shift())
        .await
        .map(Json)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}
