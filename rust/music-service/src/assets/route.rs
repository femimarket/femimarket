use axum::Router;

use crate::commands::serve::AppState;

pub fn route() -> Router<AppState> {
    Router::new()
        .merge(super::create::route::route())
        .merge(super::song::route::route())
        .merge(super::upload_image::route::route())
}
