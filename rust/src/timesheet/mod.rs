use crate::core::table::Table;
use crate::timesheet::blob::entry::Entry;
use crate::timesheet::blob::item::Item;
use crate::timesheet::blob::line::Line;
use crate::timesheet::blob::template::Template;
use axum::Router;
use axum::body::{Body, Bytes};
use axum::extract::{Path, Query};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum_extra::TypedHeader;
use axum_extra::headers::Authorization;
use axum_extra::headers::authorization::Basic;
use axum_extra::typed_header::TypedHeaderRejection;
use std::sync::Mutex;
use zerocopy::{FromBytes, IntoBytes};

pub mod blob;

pub struct State {
    pub entry: Mutex<Table<Entry>>,
    pub lines: Mutex<Table<Line>>,
    pub items: Mutex<Table<Item>>,
    // The templates people built: one row per line of a template.
    pub templates: Mutex<Table<Template>>,
}

// Every error a request can end in, with the status and the text the page shows.
pub enum AppError {
    Unauthorized,
    NoLogins,
    PageMissing,
    PageUnparsed(&'static str),
    AnswerUnbuilt,
    WrongSize,
    TimesInvalid,
    EntryMissing,
    LineMissing,
    HandedIn,
    PhotoMissing,
    PhotoTooBig,
    PhotoUnsaved,
    EntriesLocked,
    EntriesUnreadable,
    EntriesUncounted,
    LinesLocked,
    LinesUnreadable,
    LinesUncounted,
    ItemsLocked,
    ItemsUnreadable,
    ItemsUncounted,
    TemplatesLocked,
    TemplatesUnreadable,
    TemplatesUncounted,
    EntryUnchanged,
    EntryUnadded,
    LineUnchanged,
    LineUnadded,
    ItemUnchanged,
    ItemUnadded,
    TemplateUnchanged,
    TemplateUnadded,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, text) = match self {
            AppError::Unauthorized => {
                return (
                    StatusCode::UNAUTHORIZED,
                    [(header::WWW_AUTHENTICATE, "Basic realm=\"timesheet\"")],
                    "Log in to fill in your timesheet.",
                )
                    .into_response();
            }
            AppError::NoLogins => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "No one can log in yet. The server has no authbasic file. Add one to its config folder.",
            ),
            AppError::PageMissing => (StatusCode::NOT_FOUND, "This page wasn't found."),
            AppError::PageUnparsed(text) => (StatusCode::INTERNAL_SERVER_ERROR, text),
            AppError::AnswerUnbuilt => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the answer could not be built",
            ),
            AppError::WrongSize => (StatusCode::BAD_REQUEST, "This isn't a whole row."),
            AppError::TimesInvalid => (
                StatusCode::BAD_REQUEST,
                "A start or end is minutes after midnight, or -1 when not set.",
            ),
            AppError::EntryMissing => (StatusCode::NOT_FOUND, "This entry wasn't found."),
            AppError::LineMissing => (StatusCode::NOT_FOUND, "This line wasn't found."),
            AppError::HandedIn => (
                StatusCode::CONFLICT,
                "This entry was handed in, so it can't change.",
            ),
            AppError::PhotoMissing => (StatusCode::NOT_FOUND, "This photo wasn't found."),
            AppError::PhotoTooBig => (StatusCode::PAYLOAD_TOO_LARGE, "A photo is at most 20 MB."),
            AppError::PhotoUnsaved => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the photo could not be saved",
            ),
            AppError::EntriesLocked => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "The entries are busy with another save; try again.",
            ),
            AppError::EntriesUnreadable => (StatusCode::INTERNAL_SERVER_ERROR, "The entries couldn't be read."),
            AppError::EntriesUncounted => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "The entries couldn't be counted to number a new entry.",
            ),
            AppError::EntryUnchanged => (StatusCode::INTERNAL_SERVER_ERROR, "This entry couldn't be changed."),
            AppError::EntryUnadded => (StatusCode::INTERNAL_SERVER_ERROR, "This new entry couldn't be added."),
            AppError::LinesLocked => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "The lines are busy with another save; try again.",
            ),
            AppError::LinesUnreadable => (StatusCode::INTERNAL_SERVER_ERROR, "The lines couldn't be read."),
            AppError::LinesUncounted => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "The lines couldn't be counted to number a new line.",
            ),
            AppError::LineUnchanged => (StatusCode::INTERNAL_SERVER_ERROR, "This line couldn't be changed."),
            AppError::LineUnadded => (StatusCode::INTERNAL_SERVER_ERROR, "This new line couldn't be added."),
            AppError::ItemsLocked => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "The items are busy with another save; try again.",
            ),
            AppError::ItemsUnreadable => (StatusCode::INTERNAL_SERVER_ERROR, "The items couldn't be read."),
            AppError::ItemsUncounted => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "The items couldn't be counted to number a new item.",
            ),
            AppError::ItemUnchanged => (StatusCode::INTERNAL_SERVER_ERROR, "This item couldn't be changed."),
            AppError::ItemUnadded => (StatusCode::INTERNAL_SERVER_ERROR, "This new item couldn't be added."),
            AppError::TemplatesLocked => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "The templates are busy with another save; try again.",
            ),
            AppError::TemplatesUnreadable => (StatusCode::INTERNAL_SERVER_ERROR, "The templates couldn't be read."),
            AppError::TemplatesUncounted => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "The templates couldn't be counted to number a new template.",
            ),
            AppError::TemplateUnchanged => (StatusCode::INTERNAL_SERVER_ERROR, "This template couldn't be changed."),
            AppError::TemplateUnadded => (StatusCode::INTERNAL_SERVER_ERROR, "This new template couldn't be added."),
        };
        (status, text).into_response()
    }
}

const PAGES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
const ENTRY_BYTES: u64 = 192 * 65536;
const LINE_BYTES: u64 = 512 * 262144;
const ITEM_BYTES: u64 = 320 * 262144;
const TEMPLATE_BYTES: u64 = 320 * 65536;
const PHOTO_MAX: usize = 20 * 1024 * 1024;
static STATE: std::sync::OnceLock<State> = std::sync::OnceLock::new();

impl State {
    // The Basic login a request sent, checked against the authbasic file. Answers the login name, as a row's who.
    async fn authorize(
        &self,
        auth: &Result<TypedHeader<Authorization<Basic>>, TypedHeaderRejection>,
    ) -> Result<[u8; 32], AppError> {
        let TypedHeader(Authorization(basic)) =
            auth.as_ref().map_err(|_| AppError::Unauthorized)?;
        let logins = tokio::fs::read_to_string(&*crate::core::dirs::AUTHBASIC)
            .await
            .map_err(|_| AppError::NoLogins)?;
        if !logins
            .lines()
            .any(|line| line.split_once(' ') == Some((basic.username(), basic.password())))
        {
            return Err(AppError::Unauthorized);
        }
        let mut who = [0u8; 32];
        let length = basic.username().len().min(who.len());
        who[..length].copy_from_slice(&basic.username().as_bytes()[..length]);
        Ok(who)
    }
}

pub fn route() -> Router {
    let dirs = &*crate::core::dirs::DIRS;
    let name = module_path!()
        .rsplit("::")
        .next()
        .expect("the module path has a name");
    let dir = dirs.data_dir().join(name);
    std::fs::create_dir_all(&dir).expect("could not make the timesheet data folder");
    std::fs::create_dir_all(dirs.config_dir()).expect("could not make the config folder");
    let state: &'static State = STATE.get_or_init(|| State {
        entry: Mutex::new(
            Table::open(&dir, ENTRY_BYTES, ()).expect("could not open the entry table"),
        ),
        lines: Mutex::new(
            Table::open(&dir, LINE_BYTES, ()).expect("could not open the line table"),
        ),
        items: Mutex::new(
            Table::open(&dir, ITEM_BYTES, ()).expect("could not open the item table"),
        ),
        templates: Mutex::new(
            Table::open(&dir, TEMPLATE_BYTES, ()).expect("could not open the template table"),
        ),
    });
    Router::new()
        .route("/timesheet.hcl", axum::routing::get(get_page))
        .route("/timesheet/{file}", axum::routing::get(get_page))
        .route("/api/timesheet/entries", axum::routing::get(get_entries))
        .route("/api/timesheet/lines", axum::routing::get(get_lines))
        .route("/api/timesheet/items", axum::routing::get(get_items))
        .route("/api/timesheet/entry", axum::routing::post(post_entry))
        .route("/api/timesheet/line", axum::routing::post(post_line))
        .route("/api/timesheet/item", axum::routing::post(post_item))
        .route(
            "/api/timesheet/templates",
            axum::routing::get(get_templates).post(post_template),
        )
        .route("/api/timesheet/photo", axum::routing::post(post_photo))
        .route("/api/timesheet/photo/{name}", axum::routing::get(get_photo))
        .layer(axum::extract::DefaultBodyLimit::max(PHOTO_MAX))
        .with_state(state)
}

// A screen: the HCL file at the address asked for, read from src at that same path, so /timesheet/template.hcl is
// src/timesheet/template.hcl, for a logged-in person only. Any other address under /timesheet is a page: the web app.
async fn get_page(
    axum::extract::State(state): axum::extract::State<&'static State>,
    auth: Result<TypedHeader<Authorization<Basic>>, TypedHeaderRejection>,
    uri: axum::http::Uri,
) -> Result<Response, AppError> {
    if !uri.path().ends_with(".hcl") {
        let app = tokio::fs::read(crate::core::dirs::DIRS.cache_dir().join("index.html"))
            .await
            .map_err(|_| AppError::PageMissing)?;
        let response = Response::builder()
            .header(header::CONTENT_TYPE, "text/html")
            .body(Body::from(app))
            .map_err(|_| AppError::AnswerUnbuilt)?;
        return Ok(response);
    }
    state.authorize(&auth).await?;
    // The day page lives in the timesheet folder with the rest; the screen is still "timesheet".
    let path = if uri.path() == "/timesheet.hcl" { "/timesheet/timesheet.hcl" } else { uri.path() };
    let source = tokio::fs::read_to_string(format!("{PAGES}{path}"))
        .await
        .map_err(|_| AppError::PageMissing)?;
    let mut page = Vec::new();
    crate::core::hcl::command(&source, &mut page).map_err(AppError::PageUnparsed)?;
    let body = Body::from(page);
    let response = Response::builder()
        .header(header::CONTENT_TYPE, "application/json")
        .body(body)
        .map_err(|_| AppError::AnswerUnbuilt)?;
    Ok(response)
}

#[derive(serde::Deserialize)]
struct FromQuery {
    // The first day wanted, days since 1970.
    from: i32,
}

// This person's entries from a day on, as Entry rows, so a new phone has their recent days.
async fn get_entries(
    axum::extract::State(state): axum::extract::State<&'static State>,
    auth: Result<TypedHeader<Authorization<Basic>>, TypedHeaderRejection>,
    Query(query): Query<FromQuery>,
) -> Result<Response, AppError> {
    let who = state.authorize(&auth).await?;
    let entries = state.entry.lock().map_err(|_| AppError::EntriesLocked)?;
    let mut rows = Vec::new();
    for entry in entries
        .filter64(|first| first.who == who && first.day >= query.from)
        .map_err(|_| AppError::EntriesUnreadable)?
    {
        rows.extend_from_slice(entry.as_bytes());
    }
    let body = Body::from(rows);
    Ok(Response::new(body))
}

// The lines of this person's entries from a day on, as Line rows, removed ones too.
async fn get_lines(
    axum::extract::State(state): axum::extract::State<&'static State>,
    auth: Result<TypedHeader<Authorization<Basic>>, TypedHeaderRejection>,
    Query(query): Query<FromQuery>,
) -> Result<Response, AppError> {
    let who = state.authorize(&auth).await?;
    let wanted: Vec<u64> = {
        let entries = state.entry.lock().map_err(|_| AppError::EntriesLocked)?;
        entries
            .filter64(|first| first.who == who && first.day >= query.from)
            .map_err(|_| AppError::EntriesUnreadable)?
            .map(|entry| entry.id)
            .collect()
    };
    let lines = state.lines.lock().map_err(|_| AppError::LinesLocked)?;
    let mut rows = Vec::new();
    for line in lines
        .filter64(|first| first.who == who && wanted.contains(&first.entry))
        .map_err(|_| AppError::LinesUnreadable)?
    {
        rows.extend_from_slice(line.as_bytes());
    }
    let body = Body::from(rows);
    Ok(Response::new(body))
}

// The items of the lines of this person's entries from a day on, as Item rows, removed ones too.
async fn get_items(
    axum::extract::State(state): axum::extract::State<&'static State>,
    auth: Result<TypedHeader<Authorization<Basic>>, TypedHeaderRejection>,
    Query(query): Query<FromQuery>,
) -> Result<Response, AppError> {
    let who = state.authorize(&auth).await?;
    let entry_ids: Vec<u64> = {
        let entries = state.entry.lock().map_err(|_| AppError::EntriesLocked)?;
        entries
            .filter64(|first| first.who == who && first.day >= query.from)
            .map_err(|_| AppError::EntriesUnreadable)?
            .map(|entry| entry.id)
            .collect()
    };
    let line_ids: Vec<u64> = {
        let lines = state.lines.lock().map_err(|_| AppError::LinesLocked)?;
        lines
            .filter64(|first| first.who == who && entry_ids.contains(&first.entry))
            .map_err(|_| AppError::LinesUnreadable)?
            .map(|line| line.id)
            .collect()
    };
    let items = state.items.lock().map_err(|_| AppError::ItemsLocked)?;
    let mut rows = Vec::new();
    for item in items
        .filter64(|first| first.who == who && line_ids.contains(&first.line))
        .map_err(|_| AppError::ItemsUnreadable)?
    {
        rows.extend_from_slice(item.as_bytes());
    }
    let body = Body::from(rows);
    Ok(Response::new(body))
}

// Saves an entry and answers its id. The same made from the same person is the same entry, so a send repeated after a
// lost answer changes nothing; a handed-in entry is never written over.
async fn post_entry(
    axum::extract::State(state): axum::extract::State<&'static State>,
    auth: Result<TypedHeader<Authorization<Basic>>, TypedHeaderRejection>,
    posted: Bytes,
) -> Result<Response, AppError> {
    let who = state.authorize(&auth).await?;
    let mut row = Entry::read_from_bytes(&posted).map_err(|_| AppError::WrongSize)?;
    row.who = who;
    row.time = chrono::Utc::now().timestamp_millis();
    let mut entries = state.entry.lock().map_err(|_| AppError::EntriesLocked)?;
    let saved = entries
        .filter64(|first| first.who == who && first.made == row.made)
        .map_err(|_| AppError::EntriesUnreadable)?
        .map(|saved| (saved.id, saved.handed_in))
        .next();
    match saved {
        Some((_, handed_in)) if handed_in != 0 => return Err(AppError::HandedIn),
        Some((id, _)) => {
            row.id = id;
            entries
                .set(id, &mut row)
                .map_err(|_| AppError::EntryUnchanged)?;
        }
        None => {
            row.id = entries
                .records()
                .map_err(|_| AppError::EntriesUncounted)?
                .len() as u64
                + 1;
            entries
                .append(&mut row)
                .map_err(|_| AppError::EntryUnadded)?;
        }
    }
    let body = Body::from(row.id.to_string());
    Ok(Response::new(body))
}

// Saves a line of an open entry and answers its id; the same made on the same entry is the same line.
async fn post_line(
    axum::extract::State(state): axum::extract::State<&'static State>,
    auth: Result<TypedHeader<Authorization<Basic>>, TypedHeaderRejection>,
    posted: Bytes,
) -> Result<Response, AppError> {
    let who = state.authorize(&auth).await?;
    let mut row = Line::read_from_bytes(&posted).map_err(|_| AppError::WrongSize)?;
    if !(-1..1440).contains(&row.start) || !(-1..1440).contains(&row.end) {
        return Err(AppError::TimesInvalid);
    }
    // Only this person's entry, while it isn't handed in.
    let handed_in = state
        .entry
        .lock()
        .map_err(|_| AppError::EntriesLocked)?
        .id(row.entry)
        .map_err(|_| AppError::EntriesUnreadable)?
        .filter(|entry| entry.who == who)
        .ok_or(AppError::EntryMissing)?
        .handed_in;
    if handed_in != 0 {
        return Err(AppError::HandedIn);
    }
    row.who = who;
    row.time = chrono::Utc::now().timestamp_millis();
    let mut lines = state.lines.lock().map_err(|_| AppError::LinesLocked)?;
    let saved = lines
        .filter64(|first| first.entry == row.entry && first.made == row.made)
        .map_err(|_| AppError::LinesUnreadable)?
        .map(|saved| saved.id)
        .next();
    match saved {
        Some(id) => {
            row.id = id;
            lines
                .set(id, &mut row)
                .map_err(|_| AppError::LineUnchanged)?;
        }
        None => {
            row.id = lines
                .records()
                .map_err(|_| AppError::LinesUncounted)?
                .len() as u64
                + 1;
            lines
                .append(&mut row)
                .map_err(|_| AppError::LineUnadded)?;
        }
    }
    let body = Body::from(row.id.to_string());
    Ok(Response::new(body))
}

// Saves an item of a line of an open entry and answers its id; the same made in the same line is the same item.
async fn post_item(
    axum::extract::State(state): axum::extract::State<&'static State>,
    auth: Result<TypedHeader<Authorization<Basic>>, TypedHeaderRejection>,
    posted: Bytes,
) -> Result<Response, AppError> {
    let who = state.authorize(&auth).await?;
    let mut row = Item::read_from_bytes(&posted).map_err(|_| AppError::WrongSize)?;
    let entry = {
        let lines = state.lines.lock().map_err(|_| AppError::LinesLocked)?;
        lines
            .id(row.line)
            .map_err(|_| AppError::LinesUnreadable)?
            .filter(|line| line.who == who)
            .ok_or(AppError::LineMissing)?
            .entry
    };
    // Only this person's entry, while it isn't handed in.
    let handed_in = state
        .entry
        .lock()
        .map_err(|_| AppError::EntriesLocked)?
        .id(entry)
        .map_err(|_| AppError::EntriesUnreadable)?
        .filter(|entry| entry.who == who)
        .ok_or(AppError::EntryMissing)?
        .handed_in;
    if handed_in != 0 {
        return Err(AppError::HandedIn);
    }
    row.who = who;
    row.time = chrono::Utc::now().timestamp_millis();
    let mut items = state.items.lock().map_err(|_| AppError::ItemsLocked)?;
    let saved = items
        .filter64(|first| first.line == row.line && first.made == row.made)
        .map_err(|_| AppError::ItemsUnreadable)?
        .map(|saved| saved.id)
        .next();
    match saved {
        Some(id) => {
            row.id = id;
            items
                .set(id, &mut row)
                .map_err(|_| AppError::ItemUnchanged)?;
        }
        None => {
            row.id = items
                .records()
                .map_err(|_| AppError::ItemsUncounted)?
                .len() as u64
                + 1;
            items
                .append(&mut row)
                .map_err(|_| AppError::ItemUnadded)?;
        }
    }
    let body = Body::from(row.id.to_string());
    Ok(Response::new(body))
}

// Every template anyone built, as Template rows: one per line, the lines of one template sharing its made and who.
async fn get_templates(
    axum::extract::State(state): axum::extract::State<&'static State>,
    auth: Result<TypedHeader<Authorization<Basic>>, TypedHeaderRejection>,
) -> Result<Response, AppError> {
    state.authorize(&auth).await?;
    let templates = state.templates.lock().map_err(|_| AppError::TemplatesLocked)?;
    let rows = templates
        .records()
        .map_err(|_| AppError::TemplatesUnreadable)?
        .as_bytes()
        .to_vec();
    let body = Body::from(rows);
    Ok(Response::new(body))
}

// Saves one line of a template someone built and answers its id; the same made and position from the same person is
// the same line.
async fn post_template(
    axum::extract::State(state): axum::extract::State<&'static State>,
    auth: Result<TypedHeader<Authorization<Basic>>, TypedHeaderRejection>,
    posted: Bytes,
) -> Result<Response, AppError> {
    let who = state.authorize(&auth).await?;
    let mut row = Template::read_from_bytes(&posted).map_err(|_| AppError::WrongSize)?;
    row.who = who;
    row.time = chrono::Utc::now().timestamp_millis();
    let mut templates = state.templates.lock().map_err(|_| AppError::TemplatesLocked)?;
    let saved = templates
        .filter64(|first| {
            first.who == who && first.made == row.made && first.position == row.position
        })
        .map_err(|_| AppError::TemplatesUnreadable)?
        .map(|saved| saved.id)
        .next();
    match saved {
        Some(id) => {
            row.id = id;
            templates
                .set(id, &mut row)
                .map_err(|_| AppError::TemplateUnchanged)?;
        }
        None => {
            row.id = templates
                .records()
                .map_err(|_| AppError::TemplatesUncounted)?
                .len() as u64
                + 1;
            templates
                .append(&mut row)
                .map_err(|_| AppError::TemplateUnadded)?;
        }
    }
    let body = Body::from(row.id.to_string());
    Ok(Response::new(body))
}

// Saves a photo's bytes under a new random name and answers the name, which a Photos item then holds.
async fn post_photo(
    axum::extract::State(state): axum::extract::State<&'static State>,
    auth: Result<TypedHeader<Authorization<Basic>>, TypedHeaderRejection>,
    posted: Bytes,
) -> Result<Response, AppError> {
    state.authorize(&auth).await?;
    if posted.len() > PHOTO_MAX {
        return Err(AppError::PhotoTooBig);
    }
    let name = uuid::Uuid::new_v4().simple().to_string();
    tokio::fs::write(crate::core::dirs::DIRS.data_dir().join("timesheet").join(&name), &posted)
        .await
        .map_err(|_| AppError::PhotoUnsaved)?;
    let body = Body::from(name);
    Ok(Response::new(body))
}

// A saved photo's bytes. The page's image fetches it without the login, so the name is 32 random hex digits.
async fn get_photo(
    axum::extract::State(_state): axum::extract::State<&'static State>,
    Path(name): Path<String>,
) -> Result<Response, AppError> {
    if name.len() != 32 || !name.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(AppError::PhotoMissing);
    }
    let bytes = tokio::fs::read(crate::core::dirs::DIRS.data_dir().join("timesheet").join(&name))
        .await
        .map_err(|_| AppError::PhotoMissing)?;
    let body = Body::from(bytes);
    Ok(Response::new(body))
}
