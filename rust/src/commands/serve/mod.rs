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
    pub geo_database_url: String,
    pub motis_url: String,
    pub media_dir: String,
    pub weight_solver_max_seconds: i32,
    pub weight_solver_workers: i32,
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
