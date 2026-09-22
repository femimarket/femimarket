use axum::Router;

use crate::commands::serve::AppState;

pub(crate) fn route() -> Router<AppState> {
    Router::new()
        .merge(super::upload::route::route())
        .merge(super::extract_image::route::route())
        .merge(super::extract_lyrics::route::route())
        .merge(super::extract_genre::route::route())
}
