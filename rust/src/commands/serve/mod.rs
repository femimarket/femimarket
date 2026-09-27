pub mod command;
pub mod couch;
pub mod frpc;
pub mod phpfm;
pub mod spring;
pub mod web;

use axum::extract::Request;
use axum::middleware::Next;
use axum::response::Response;
use std::sync::OnceLock;
use std::time::Instant;

#[derive(Clone)]
pub struct AppState {
    pub database: std::sync::Arc<crate::file::FileDbService>,
    pub geo_database_url: String,
    pub motis_url: String,
    pub fs_url: String,
    pub weight_solver_max_seconds: i32,
    pub weight_solver_workers: i32,
}

pub struct SecurityAddon;

impl utoipa::Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        openapi.components.get_or_insert_default().add_security_scheme(
            "bearer",
            utoipa::openapi::security::SecurityScheme::Http(
                utoipa::openapi::security::HttpBuilder::new()
                    .scheme(utoipa::openapi::security::HttpAuthScheme::Bearer)
                    .build(),
            ),
        );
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
