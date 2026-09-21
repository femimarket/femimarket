use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use axum::Router;

use super::handle::PublicShift;
use crate::commands::serve::AppState;

pub(crate) fn route() -> Router<AppState> {
    Router::new().route("/shifts", axum::routing::get(list))
}

#[utoipa::path(get, path = "/shifts", tag = "shifts", responses((status = OK, body = Vec<PublicShift>)))]
#[tracing::instrument(skip_all)]
pub(crate) async fn list(
    State(state): State<AppState>,
) -> Result<Json<Vec<PublicShift>>, (StatusCode, String)> {
    super::handle::list(&state.db_service)
        .await
        .map(Json)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
}
