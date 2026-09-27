// use crate::api;
// use axum::http::Uri;
// use axum::middleware::Next;
// use axum::routing::post;
// use axum::{
//     extract::Request,
//     http::{header, StatusCode},
//     response::{IntoResponse, Response},
//     Router,
// };
// use axum_core::extract::DefaultBodyLimit;
// use std::collections::HashMap;
// use std::net::SocketAddr;
// use std::path::{Path, PathBuf};
// use std::sync::Arc;
// use std::sync::OnceLock;
// use std::time::Instant;
// use tower_http::cors::{Any, CorsLayer};
//
// #[derive(Clone)]
// pub struct AppState {
//     pub fs_url: String,
//     pub db_service: db_service::graph::GraphDbService,
//     pub id_service: id_service::graph::GraphIdService,
//     pub user_url: String,
// }
//
// pub struct SecurityAddon;
//
// impl utoipa::Modify for SecurityAddon {
//     fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
//         openapi.components.get_or_insert_default().add_security_scheme(
//             "bearer",
//             utoipa::openapi::security::SecurityScheme::Http(
//                 utoipa::openapi::security::HttpBuilder::new()
//                     .scheme(utoipa::openapi::security::HttpAuthScheme::Bearer)
//                     .build(),
//             ),
//         );
//     }
// }
//
// // One INFO event per HTTP request, in logfmt style:
// // `INFO access: method=GET path=/foo status=200 duration_ms=4 ip=1.2.3.4`
// // Uses `target: "access"` instead of the module path so the line stays short
// // and grep-friendly. Behind ngrok the real client IP is in X-Forwarded-For;
// // peer-level it'd be 127.0.0.1.
// async fn log_requests(request: Request, next: Next) -> Response {
//     let method = request.method().clone();
//     let uri = request.uri().clone();
//     // Behind ngrok: X-Forwarded-For for real client IP, X-Forwarded-Host for
//     // the public hostname (api.earnfemi.com etc.). Fall back to Host header
//     // if the proxy headers aren't set (direct hit to :3000).
//     let ip = request
//         .headers()
//         .get("x-forwarded-for")
//         .and_then(|v| v.to_str().ok())
//         .and_then(|s| s.split(',').next())
//         .map(str::trim)
//         .unwrap_or("?")
//         .to_string();
//     let host = request
//         .headers()
//         .get("x-forwarded-host")
//         .or_else(|| request.headers().get(axum::http::header::HOST))
//         .and_then(|v| v.to_str().ok())
//         .and_then(|s| s.split(':').next())
//         .map(str::trim)
//         .unwrap_or("?")
//         .to_string();
//
//     let start = Instant::now();
//     let response = next.run(request).await;
//     let duration_ms = start.elapsed().as_millis();
//     let status = response.status();
//
//     // On any error — including the extractor rejections (bad params, malformed
//     // body) that never reach api_handler — buffer the response body, which holds
//     // the reason, and put it on the line. Success: log without touching the body.
//     if status.is_client_error() || status.is_server_error() {
//         let (parts, body) = response.into_parts();
//         let bytes = axum::body::to_bytes(body, usize::MAX).await.unwrap_or_default();
//         let error = String::from_utf8_lossy(&bytes);
//         // 5xx is our fault (ERROR); 4xx is the client's (WARN).
//         if status.is_server_error() {
//             tracing::event!(
//                 tracing::Level::ERROR,
//                 path = %uri, host = %host, method = %method,
//                 status = status.as_u16(), duration_ms, ip = %ip,
//                 error = %error,
//             );
//         } else {
//             tracing::event!(
//                 tracing::Level::WARN,
//                 path = %uri, host = %host, method = %method,
//                 status = status.as_u16(), duration_ms, ip = %ip,
//                 error = %error,
//             );
//         }
//         axum::response::Response::from_parts(parts, axum::body::Body::from(bytes))
//     } else {
//         tracing::event!(
//             tracing::Level::INFO,
//             path = %uri, host = %host, method = %method,
//             status = status.as_u16(), duration_ms, ip = %ip,
//         );
//         response
//     }
// }
//
// #[derive(utoipa::OpenApi)]
// #[openapi(
//     paths(
//         crate::assets::create::route::create,
//         crate::assets::song::upload::route::upload,
//         crate::assets::song::extract_image::route::extract_image,
//         crate::assets::song::extract_lyrics::route::extract_lyrics,
//         crate::assets::song::extract_genre::route::extract_genre,
//         crate::assets::upload_image::route::upload_image,
//         crate::lyrics::create::route::create,
//     ),
//     modifiers(&SecurityAddon)
// )]
// pub struct ApiDoc;
//
// pub async fn start_server(db_service: db_service::graph::GraphDbService, id_service: id_service::graph::GraphIdService, fs_url: &str, user_url: &str) -> Result<Router, Box<dyn std::error::Error>> {
//     tracing::info!("Starting server");
//
//     let femi_market_dir = WEB_DIR_LOCK.get().unwrap().clone();
//
//     let root = Path::new(&femi_market_dir);
//     let mut map = HashMap::new();
//     let mut stack: Vec<PathBuf> = vec![root.to_path_buf()];
//     while let Some(dir) = stack.pop() {
//         let Ok(entries) = std::fs::read_dir(&dir) else {
//             continue;
//         };
//         for entry in entries.flatten() {
//             let path = entry.path();
//             if path.is_dir() {
//                 stack.push(path);
//             } else if let Ok(bytes) = std::fs::read(&path) {
//                 let rel = path
//                     .strip_prefix(root)
//                     .expect("strip_prefix")
//                     .components()
//                     .map(|c| c.as_os_str().to_string_lossy())
//                     .collect::<Vec<_>>()
//                     .join("/");
//                 map.insert(rel, bytes);
//             }
//         }
//     }
//
//     let femi_market = Arc::new(map);
//     let femi_market2 = femi_market.clone();
//     tracing::info!(dir = %femi_market_dir, files = femi_market.len(), "loaded femi.market assets");
//     Ok(Router::new()
//         .merge(crate::assets::route::route())
//         .merge(crate::lyrics::route::route())
//         .route("/", post(api::handler::api).fallback(move |uri: Uri| {
//             let dir = femi_market.clone();
//             handle_fallback(uri.clone(), dir)
//         }))
//         .layer(DefaultBodyLimit::max((1024 * 1024) * 30))
//         .layer(
//             CorsLayer::new()
//                 .allow_origin(Any)
//                 .allow_methods(Any)
//                 .allow_headers(Any),
//         )
//         .fallback(move |uri: Uri| {
//             let dir = femi_market2.clone();
//             handle_fallback(uri, dir)
//         })
//         .layer(axum::middleware::from_fn(log_requests))
//         .with_state(AppState { fs_url: fs_url.to_string(), db_service, id_service, user_url: user_url.to_string() }))
// }
//
// fn handle_fallback(uri: Uri, dir: Arc<HashMap<String, Vec<u8>>>) -> impl Future<Output=Response> {
//     async move {
//         let path = uri.path().trim_start_matches('/');
//         let primary = match path {
//             "" | "legal" | "privacy-policy" => "index.html",
//             _ => path,
//         };
//         let mut response = if let Some(bytes) = dir.get(primary) {
//             let mime = mime_guess::from_path(primary).first_or_octet_stream();
//             ([(header::CONTENT_TYPE, mime.as_ref())], bytes.clone()).into_response()
//         } else {
//             (StatusCode::NOT_FOUND, "404").into_response()
//         };
//         response.headers_mut().insert(
//             "Document-Isolation-Policy",
//             "isolate-and-credentialless".parse().unwrap(),
//         );
//         response
//     }
// }
//
// pub static WEB_DIR_LOCK: OnceLock<String> = OnceLock::new();
// pub static ALIBABA_STUDIO_API_LOCK: OnceLock<String> = OnceLock::new();
// pub static ALIBABA_STUDIO_BASE_LOCK: OnceLock<String> = OnceLock::new();
// pub static FAL_KEY_LOCK: OnceLock<String> = OnceLock::new();
// pub static COMFY_KEY_LOCK: OnceLock<String> = OnceLock::new();
// pub static NGROK_AI_LOCK: OnceLock<String> = OnceLock::new();
// pub static NGROK_AI_URL_LOCK: OnceLock<String> = OnceLock::new();
// pub static QWEN_ASR_0_6B_DIR_LOCK: OnceLock<String> = OnceLock::new();
//
// pub static COMFY_FLUX2_KLEIN_I2I_WORKFLOW_LOCK: OnceLock<String> = OnceLock::new();
// pub static COMFY_FLUX2_DEV_I2I_WORKFLOW_LOCK: OnceLock<String> = OnceLock::new();
// pub static COMFY_LTX2_3A2V_WORKFLOW_LOCK: OnceLock<String> = OnceLock::new();
// pub static SSLPUB_LOCK: OnceLock<String> = OnceLock::new();
// pub static SSLPRIV_LOCK: OnceLock<String> = OnceLock::new();
//
// pub async fn serve(
//     db_service: db_service::graph::GraphDbService,
//     id_service: id_service::graph::GraphIdService,
//     fs_url: &str,
//     user_url: &str,
//     web_dir: String,
//     alibaba_studio_api: String,
//     alibaba_studio_base: String,
//     fal_key: String,
//     comfy_key: String,
//     ngrok_ai: String,
//     ngrok_ai_url: String,
//     qwen_asr_0_6b_dir: String,
//     comfy_flux2_klein_i2i_workflow: String,
//     comfy_flux2_dev_i2i_workflow: String,
//     comfy_ltx2_3a2v_workflow: String,
//     sslpub: String,
//     sslpriv: String,
// ) -> Result<(), Box<dyn std::error::Error>> {
//     // Both ring and aws-lc-rs are in the dependency tree, so rustls can't
//     // auto-select a crypto provider — pick one before any TLS config is built.
//     rustls::crypto::aws_lc_rs::default_provider()
//         .install_default()
//         .expect("install rustls crypto provider");
//
//     WEB_DIR_LOCK.set(web_dir).expect("web_dir already set");
//     ALIBABA_STUDIO_API_LOCK
//         .set(alibaba_studio_api)
//         .expect("alibaba_studio_api already set");
//     ALIBABA_STUDIO_BASE_LOCK
//         .set(alibaba_studio_base)
//         .expect("alibaba_studio_base already set");
//     FAL_KEY_LOCK.set(fal_key).expect("fal_key already set");
//     COMFY_KEY_LOCK.set(comfy_key).expect("comfy_key already set");
//     NGROK_AI_LOCK.set(ngrok_ai).expect("ngrok_ai already set");
//     NGROK_AI_URL_LOCK
//         .set(ngrok_ai_url)
//         .expect("ngrok_ai_url already set");
//     QWEN_ASR_0_6B_DIR_LOCK
//         .set(qwen_asr_0_6b_dir)
//         .expect("qwen_asr_0_6b_dir already set");
//     COMFY_LTX2_3A2V_WORKFLOW_LOCK
//         .set(tokio::fs::read_to_string(&comfy_ltx2_3a2v_workflow).await.expect("reading comfy_ltx2_3a2v_workflow"))
//         .expect("comfy_ltx2_3a2v_workflow already set");
//     COMFY_FLUX2_KLEIN_I2I_WORKFLOW_LOCK
//         .set(tokio::fs::read_to_string(&comfy_flux2_klein_i2i_workflow).await.expect("reading comfy_flux2_klein_i2i_workflow"))
//         .expect("comfy_flux2_klein_i2i_workflow already set");
//     COMFY_FLUX2_DEV_I2I_WORKFLOW_LOCK
//         .set(tokio::fs::read_to_string(&comfy_flux2_dev_i2i_workflow).await.expect("reading comfy_flux2_dev_i2i_workflow"))
//         .expect("comfy_flux2_dev_i2i_workflow already set");
//     SSLPUB_LOCK.set(sslpub).expect("sslpub already set");
//     SSLPRIV_LOCK.set(sslpriv).expect("sslpriv already set");
//
//     let app = start_server(db_service, id_service, fs_url, user_url).await?;
//     let addr = SocketAddr::from(([0, 0, 0, 0], std::env::var("PORT").unwrap_or_else(|_| "9000".to_string()).parse().expect("parse PORT")));
//     let tls = axum_server::tls_rustls::RustlsConfig::from_pem_file(
//         SSLPUB_LOCK.get().unwrap(),
//         SSLPRIV_LOCK.get().unwrap(),
//     )
//     .await
//     .expect("load TLS cert/key");
//     tracing::info!("listening (https) on {}", addr);
//     axum_server::bind(addr)
//         .serve(app.into_make_service())
//         .await
//         .expect("serve");
//     Ok(())
// }
