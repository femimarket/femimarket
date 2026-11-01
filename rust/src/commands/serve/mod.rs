use axum::Router;
use axum::body::Body;
use axum::extract::OriginalUri;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::http::header::{CONNECTION, CONTENT_LENGTH, HOST, TRANSFER_ENCODING};
use axum::http::{HeaderName, HeaderValue};
use axum::middleware::Next;
use axum::response::Response;
use owo_colors::OwoColorize;
use std::sync::OnceLock;
use std::time::Instant;
use tokio::io::AsyncBufReadExt;
use tower_http::services::{ServeDir, ServeFile};
use tower_http::set_header::SetResponseHeaderLayer;
pub struct Service {
    pub host: Option<String>,
    pub run: Option<String>,
    pub path: Option<String>,
    pub addr: Option<String>,
    pub color: Option<String>,
    pub strip_prefix: bool,
}
mod forward;
pub mod route;
pub use self::forward::forward;
mod gatekeep_media;
use self::gatekeep_media::gatekeep_media;
tokio::task_local! {
    pub (crate) static CALLER : std::cell::Cell < (u64, [u8; 32], [u8; crate
    ::user::list_id::UserListId::DISPLAY_NAME_BYTES], usize) >; pub (crate) static SPAN :
    std::cell::Cell < SpanFields >;
}
#[derive(Clone, Copy)]
pub struct SpanFields {
    pub name: [u8; 63],
    pub name_length: usize,
    pub message: [u8; 255],
    pub message_length: usize,
    pub file: [u8; 127],
    pub file_length: usize,
    pub prompt: [u8; 511],
    pub prompt_length: usize,
    pub reply: [u8; 1023],
    pub reply_length: usize,
    pub event_level: u8,
    pub event: [u8; 255],
    pub event_length: usize,
    pub static_message: [u8; 127],
    pub static_message_length: usize,
}
struct SpanVisit<'a>(&'a mut SpanFields, bool);
impl SpanVisit<'_> {
    fn slot(&mut self, field: &tracing::field::Field) -> Option<(&mut [u8], &mut usize)> {
        match field.name() {
            "message" if self.1 => Some((&mut self.0.event[..], &mut self.0.event_length)),
            "message" => Some((&mut self.0.message[..], &mut self.0.message_length)),
            "file" => Some((&mut self.0.file[..], &mut self.0.file_length)),
            "prompt" => Some((&mut self.0.prompt[..], &mut self.0.prompt_length)),
            "reply" => Some((&mut self.0.reply[..], &mut self.0.reply_length)),
            "static_message" => Some((
                &mut self.0.static_message[..],
                &mut self.0.static_message_length,
            )),
            _ => None,
        }
    }
}
impl tracing::field::Visit for SpanVisit<'_> {
    fn record_str(&mut self, field: &tracing::field::Field, value: &str) {
        match self.slot(field) {
            Some((buffer, length)) => {
                let kept = value.len().min(buffer.len());
                let whole = match std::str::from_utf8(&value.as_bytes()[..kept]) {
                    Ok(_) => kept,
                    Err(error) => error.valid_up_to(),
                };
                buffer[..whole].copy_from_slice(&value.as_bytes()[..whole]);
                *length = whole;
            }
            None => {}
        }
    }
    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        match self.slot(field) {
            Some((buffer, length)) => {
                let capacity = buffer.len();
                let written = {
                    let mut unwritten = &mut buffer[..];
                    match std::io::Write::write_fmt(&mut unwritten, format_args!("{value:?}")) {
                        Ok(()) => capacity - unwritten.len(),
                        Err(_) => capacity - unwritten.len(),
                    }
                };
                *length = match std::str::from_utf8(&buffer[..written]) {
                    Ok(_) => written,
                    Err(error) => error.valid_up_to(),
                };
            }
            None => {}
        }
    }
}
pub struct SpanLog;
impl<S: tracing::Subscriber> tracing_subscriber::Layer<S> for SpanLog {
    fn on_new_span(
        &self,
        attributes: &tracing::span::Attributes<'_>,
        _id: &tracing::span::Id,
        _context: tracing_subscriber::layer::Context<'_, S>,
    ) {
        if attributes.metadata().fields().field("status").is_none() {
            return;
        }
        match SPAN.try_with(|cell| {
            let mut fields: SpanFields = unsafe { std::mem::zeroed() };
            let name = attributes.metadata().name().as_bytes();
            fields.name_length = name.len().min(fields.name.len());
            fields.name[..fields.name_length].copy_from_slice(&name[..fields.name_length]);
            attributes.record(&mut SpanVisit(&mut fields, false));
            cell.set(fields);
        }) {
            Ok(()) => {}
            Err(_) => {}
        }
    }
    fn on_record(
        &self,
        _id: &tracing::span::Id,
        values: &tracing::span::Record<'_>,
        _context: tracing_subscriber::layer::Context<'_, S>,
    ) {
        match SPAN.try_with(|cell| {
            let mut fields = cell.get();
            values.record(&mut SpanVisit(&mut fields, false));
            cell.set(fields);
        }) {
            Ok(()) => {}
            Err(_) => {}
        }
    }
    fn on_event(
        &self,
        event: &tracing::Event<'_>,
        _context: tracing_subscriber::layer::Context<'_, S>,
    ) {
        let level = match *event.metadata().level() {
            tracing::Level::ERROR => 3,
            tracing::Level::WARN => 2,
            tracing::Level::INFO => 1,
            _ => 0,
        };
        match SPAN.try_with(|cell| {
            let mut fields = cell.get();
            if level > fields.event_level {
                fields.event_level = level;
                if level >= 2 {
                    fields.event_length = 0;
                    event.record(&mut SpanVisit(&mut fields, true));
                }
                cell.set(fields);
            }
        }) {
            Ok(()) => {}
            Err(_) => {}
        }
    }
}
static LOG_WRITER: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
mod log_requests;
pub use self::log_requests::log_requests;
pub mod frpc;
pub use self::frpc::frpc;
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
    /// the path of the rota solver's model, zero-padded; ROTA_MODEL
    pub rota_model: [u8; 1024],
    /// ROTA_EDIT_CHARS, the longest chat message the rota's edit room reads; a longer one is answered without the model
    pub rota_edit_chars: usize,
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
        let mut found: [std::mem::MaybeUninit<UserListId>; 1000] =
            unsafe { std::mem::MaybeUninit::uninit().assume_init() };
        let count = self
            .database
            .filter1000(
                crate::user::list_id::KIND_USER_LIST_ID,
                |user_list_id: &UserListId| {
                    user_list_id.passes_filter(
                        &me,
                        (UserListId::OP_EQ as u64) << (3 * UserListId::FIELD_PASSWORD),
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
            span.record("status", 401)
                .record("message", "no user with this password");
            return Err((StatusCode::UNAUTHORIZED, "no user with this password"));
        }
        let mut user = unsafe { found[0].assume_init_read() };
        user.list_id();
        span.record("user", tracing::field::display(&user.id));
        let mut name = [0u8; UserListId::DISPLAY_NAME_BYTES];
        let name_length = match UserListId::display_name(
            self.database.as_ref(),
            &self.media_dir,
            user.id,
            &mut name,
        )
        .await
        {
            Ok(length) => length,
            Err(error) => {
                tracing::warn!(user = user.id, error, "no name for the log line");
                0
            }
        };
        match CALLER.try_with(|caller| caller.set((user.id, me.password, name, name_length))) {
            Ok(()) => {}
            Err(_) => {
                tracing::warn!(
                    user = user.id,
                    "require ran outside log_requests, so this caller is not on the log line"
                )
            }
        }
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
        if user_list_id.user_type == crate::user::list_id::UserListId::USER_TYPE_MANAGEMENT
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
