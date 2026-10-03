use axum::extract::Request;
use axum::middleware::Next;
use axum::response::Response;
use std::sync::OnceLock;
use std::time::Instant;
use axum::http::{HeaderName, HeaderValue};
use axum::Router;
use tokio::io::AsyncBufReadExt;
use tower_http::services::{ServeDir, ServeFile};
use tower_http::set_header::SetResponseHeaderLayer;
use axum::body::Body;
use axum::extract::{DefaultBodyLimit, OriginalUri};
use axum::http::header::{CONNECTION, CONTENT_LENGTH, HOST, TRANSFER_ENCODING};
use axum::http::StatusCode;
use axum::response::Redirect;
use axum::routing::{get, post};
use tower_http::cors::{Any, CorsLayer};
use owo_colors::{AnsiColors, OwoColorize};
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use tower::ServiceExt;
pub struct Service {
    pub host: Option<String>,
    pub run: Option<String>,
    pub path: Option<String>,
    pub addr: Option<String>,
    pub ssldir: Option<std::path::PathBuf>,
    pub color: Option<String>,
    pub strip_prefix: bool,
}
pub mod command;
pub use self::command::command;
pub mod route;
mod forward;
use self::forward::forward;
mod gatekeep_media;
use self::gatekeep_media::gatekeep_media;
mod log_requests;
use self::log_requests::log_requests;
pub mod frpc;
pub use self::frpc::frpc;
pub mod phpfm;
pub use self::phpfm::phpfm;
pub mod spring;
pub use self::spring::spring;
pub mod web;
pub use self::web::web;
#[derive(Clone)]
pub struct AppState {
    pub database: std::sync::Arc<crate::file::FileDbService>,
    pub media_dir: String,
    pub anthropic_url: String,
    pub anthropic_api_key: String,
    pub anthropic_model: String,
}
impl AppState {
    pub(crate) async fn require(
        &self,
        token: &str,
        span: &tracing::Span,
        user_type_mask: u8,
        message: &'static str,
    ) -> Result<crate::user::list_id::UserListId, (StatusCode, &'static str)> {
        use crate::db_service::DbService;
        use crate::user::list_id::UserListId;
        let mut me: UserListId = unsafe { std::mem::zeroed() };
        me.password
            .get_mut(..token.len())
            .ok_or_else(|| {
                span.record("status", 401)
                    .record("message", "no user with this password");
                (StatusCode::UNAUTHORIZED, "no user with this password")
            })?
            .copy_from_slice(token.as_bytes());
        let mut found: [std::mem::MaybeUninit<UserListId>; 1000] = unsafe {
            std::mem::MaybeUninit::uninit().assume_init()
        };
        let count = self
            .database
            .filter1000(
                crate::user::list_id::KIND_USER_LIST_ID,
                |user_list_id: &UserListId| {
                    user_list_id
                        .passes_filter(
                            &me,
                            (UserListId::OP_EQ as u64)
                                << (3 * UserListId::FIELD_PASSWORD),
                        )
                },
                &mut found,
            )
            .await
            .map_err(|error| {
                span.record("status", 500).record("message", error);
                (StatusCode::INTERNAL_SERVER_ERROR, error)
            })?;
        if count == 0 {
            span.record("status", 401).record("message", "no user with this password");
            return Err((StatusCode::UNAUTHORIZED, "no user with this password"));
        }
        let mut user = unsafe { found[0].assume_init_read() };
        user.list_id();
        span.record("user", tracing::field::display(&user.id));
        if user_type_mask & (1 << user.user_type) == 0 {
            span.record("status", 403).record("message", message);
            return Err((StatusCode::FORBIDDEN, message));
        }
        Ok(user)
    }
    pub(crate) fn require_owner(
        user_list_id: &crate::user::list_id::UserListId,
        span: &tracing::Span,
        owner_id: u64,
        message: &'static str,
    ) -> Result<(), (StatusCode, &'static str)> {
        if user_list_id.user_type
            == crate::user::list_id::UserListId::USER_TYPE_MANAGEMENT
            || user_list_id.id == owner_id
        {
            return Ok(());
        }
        span.record("status", 403).record("message", message);
        Err((StatusCode::FORBIDDEN, message))
    }
}
pub static ALIBABA_STUDIO_API_LOCK: OnceLock<String> = OnceLock::new();
pub static ALIBABA_STUDIO_BASE_LOCK: OnceLock<String> = OnceLock::new();
pub static FAL_KEY_LOCK: OnceLock<String> = OnceLock::new();
pub static COMFY_KEY_LOCK: OnceLock<String> = OnceLock::new();
pub static NGROK_AI_LOCK: OnceLock<String> = OnceLock::new();
pub static NGROK_AI_URL_LOCK: OnceLock<String> = OnceLock::new();
pub static QWEN_ASR_0_6B_DIR_LOCK: OnceLock<String> = OnceLock::new();
pub static COMFY_FLUX2_KLEIN_I2I_WORKFLOW_LOCK: OnceLock<String> = OnceLock::new();
pub static COMFY_FLUX2_DEV_I2I_WORKFLOW_LOCK: OnceLock<String> = OnceLock::new();
pub static COMFY_LTX2_3A2V_WORKFLOW_LOCK: OnceLock<String> = OnceLock::new();
pub static SSLPUB_LOCK: OnceLock<String> = OnceLock::new();
pub static SSLPRIV_LOCK: OnceLock<String> = OnceLock::new();
