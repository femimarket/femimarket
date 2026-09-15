use axum::extract::{FromRef, FromRequestParts};
use axum::http::request::Parts;
use axum::http::StatusCode;
use axum::RequestPartsExt;
use axum::Router;
use axum_extra::headers::authorization::Bearer;
use axum_extra::headers::Authorization;
use axum_extra::TypedHeader;
use mysql_async::Pool;

use super::User;

pub fn route() -> Router<Pool> {
    Router::new()
        .merge(super::post::route::route())
        .merge(super::put::route::route())
        .merge(super::get::route::route())
}

pub struct Me {
    pub user: User,
}

impl<S> FromRequestParts<S> for Me
where
    S: Send + Sync,
    Pool: FromRef<S>,
{
    type Rejection = (StatusCode, String);

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let pool = Pool::from_ref(state);
        let TypedHeader(Authorization(bearer)) = parts
            .extract::<TypedHeader<Authorization<Bearer>>>()
            .await
            .map_err(|e| (StatusCode::UNAUTHORIZED, e.to_string()))?;
        let user = super::get::me::handle::me(&pool, bearer.token())
            .await
            .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?
            .ok_or((StatusCode::UNAUTHORIZED, "no user with this password".to_string()))?;
        Ok(Me { user })
    }
}
