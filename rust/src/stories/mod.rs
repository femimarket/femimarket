use crate::core::table::{Row, Table};
use crate::stories::blob::asset::Asset;
use crate::stories::blob::storyboard::{CutTransition, EnvironmentSpec, ShotNode, Storyboard};
use axum::Router;
use axum::body::Body;
use axum::extract::{Path, Query, Request};
use axum::http::{StatusCode, header};
use axum::response::Response;
use tower::ServiceExt;
use zerocopy::{FromBytes, IntoBytes};

pub mod blob;

pub struct State {
    // The storyboard table: one row per storyboard, the whole record.
    pub storyboards: std::sync::Mutex<Table<Storyboard>>,
    // The asset table: one row per media file, its id and the name its bytes are kept under in files.
    pub assets: std::sync::Mutex<Table<Asset>>,
    // The files folder: each media file by the name its asset row gives it.
    pub files: std::path::PathBuf,
}

static STATE: std::sync::OnceLock<State> = std::sync::OnceLock::new();

// Sparse, as every table file is: the file takes only the rows written.
const STORYBOARD_BYTES: u64 = size_of::<Storyboard>() as u64 * 2_000;
const ASSET_BYTES: u64 = size_of::<Asset>() as u64 * 1_000_000;

// The page, read from disk on every request, so an edit shows on the next load without a rebuild.
const INDEX: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/stories/index.hcl");

const LOCKED: (StatusCode, &str) = (StatusCode::INTERNAL_SERVER_ERROR, "the table is locked");
const NO_STORYBOARD: (StatusCode, &str) = (StatusCode::NOT_FOUND, "there is no storyboard with that id");

pub fn route() -> Router {
    let dir = crate::core::dirs::DIRS.data_dir().join("stories");
    let files = dir.join("files");
    std::fs::create_dir_all(&files).expect("could not make the stories files folder");
    let state: &'static State = STATE.get_or_init(|| State {
        storyboards: std::sync::Mutex::new(
            Table::<Storyboard>::open(&dir, STORYBOARD_BYTES, ()).expect("could not open the storyboard table"),
        ),
        assets: std::sync::Mutex::new(
            Table::<Asset>::open(&dir, ASSET_BYTES, ()).expect("could not open the asset table"),
        ),
        files,
    });
    Router::new()
        .route("/stories.hcl", axum::routing::get(get_index))
        .route("/api/stories/files/{name}", axum::routing::get(get_files))
        .route("/api/stories/assets", axum::routing::get(get_assets))
        .route("/api/stories/storyboards", axum::routing::get(get_storyboards).post(post_storyboards))
        .route("/api/stories/storyboards/{id}/scenes", axum::routing::get(get_scenes).post(post_scenes))
        .route("/api/stories/storyboards/{id}/scenes/{index}/archetype", axum::routing::patch(patch_scenes_archetype))
        .route("/api/stories/storyboards/{id}/scenes/{index}/atmosphere", axum::routing::patch(patch_scenes_atmosphere))
        .route("/api/stories/storyboards/{id}/scenes/{index}/lighting", axum::routing::patch(patch_scenes_lighting))
        .route("/api/stories/storyboards/{id}/shots", axum::routing::get(get_shots).post(post_shots))
        .route("/api/stories/storyboards/{id}/shots/{index}/scale", axum::routing::patch(patch_shots_scale))
        .route("/api/stories/storyboards/{id}/shots/{index}/angle", axum::routing::patch(patch_shots_angle))
        .route("/api/stories/storyboards/{id}/shots/{index}/composition", axum::routing::patch(patch_shots_composition))
        .route("/api/stories/storyboards/{id}/shots/{index}/rig", axum::routing::patch(patch_shots_rig))
        .route("/api/stories/storyboards/{id}/shots/{index}/override_intent", axum::routing::patch(patch_shots_override_intent))
        .route("/api/stories/storyboards/{id}/reel", axum::routing::get(get_reel).post(post_reel))
        .route("/api/stories/storyboards/{id}/reel/{index}/reel_start_ms", axum::routing::patch(patch_reel_reel_start_ms))
        .route("/api/stories/storyboards/{id}/reel/{index}/duration_ms", axum::routing::patch(patch_reel_duration_ms))
        .route("/api/stories/storyboards/{id}/audio_tracks", axum::routing::get(get_audio_tracks))
        .route("/api/stories/storyboards/{id}/cuts", axum::routing::get(get_cuts).post(post_cuts))
        .with_state(state)
}

#[derive(serde::Deserialize)]
pub struct ByteValue {
    // The field's new value.
    value: u8,
}
#[derive(serde::Deserialize)]
pub struct NumberValue {
    // The field's new value.
    value: u64,
}
#[derive(serde::Deserialize)]
pub struct TextValue {
    // The field's new value.
    value: String,
}
#[derive(serde::Deserialize)]
pub struct NewScene {
    // The id the device gave the scene, as a UUID's text.
    id: String,
}
#[derive(serde::Deserialize)]
pub struct NewShot {
    // The id the device gave the shot, as a UUID's text.
    id: String,
    // The scene the shot films: its place in the storyboard's scenes, from 0.
    scene: usize,
}
#[derive(serde::Deserialize)]
pub struct NewSlot {
    // The slot's place in the reel, from 0: the place after the last slot for a new one.
    index: usize,
    // The shot placed: its place in the storyboard's shots, from 0.
    shot: usize,
    // Where it starts on the master clock, in ms.
    reel_start_ms: u64,
    // How long it runs, in ms.
    duration_ms: u64,
}
#[derive(serde::Deserialize)]
pub struct NewCut {
    // The shot cut from and the shot cut to: their places in the storyboard's shots, from 0.
    from: usize,
    to: usize,
    // How the two join: one of CutTransition's OP_ consts.
    operator: u8,
}

// The page as the tree the reader draws.
async fn get_index() -> Result<Response, (StatusCode, &'static str)> {
    let source = tokio::fs::read_to_string(INDEX)
        .await
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "the page could not be read"))?;
    let mut page = Vec::new();
    crate::core::hcl::command(&source, &mut page).map_err(|error| (StatusCode::INTERNAL_SERVER_ERROR, error))?;
    let body = Body::from(page);
    let response = Response::builder()
        .header(header::CONTENT_TYPE, "application/json")
        .body(body)
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "the answer could not be made"))?;
    Ok(response)
}

// One media file's bytes, by the name its asset row gives it; a Range request gets its part.
async fn get_files(
    axum::extract::State(state): axum::extract::State<&'static State>,
    Path(name): Path<String>,
    request: Request,
) -> Result<Response, (StatusCode, &'static str)> {
    if name.contains('/') || name.contains("..") {
        return Err((StatusCode::BAD_REQUEST, "a file name has no / and no .."));
    }
    let Ok(served) = tower_http::services::ServeFile::new(state.files.join(&name)).oneshot(request).await;
    let (parts, file_body) = served.into_parts();
    let body = Body::new(file_body);
    let response = Response::from_parts(parts, body);
    Ok(response)
}

// Every asset, as Asset rows, in the order they were made.
async fn get_assets(
    axum::extract::State(state): axum::extract::State<&'static State>,
) -> Result<Response, (StatusCode, &'static str)> {
    let assets = state.assets.lock().map_err(|_| LOCKED)?;
    let rows = assets
        .records()
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "the assets could not be read"))?
        .as_bytes()
        .to_vec();
    let body = Body::from(rows);
    let response = Response::new(body);
    Ok(response)
}

// Every storyboard's first 64 bytes (its id and its counts), in row order: row n of the table is answer n, from 1.
async fn get_storyboards(
    axum::extract::State(state): axum::extract::State<&'static State>,
) -> Result<Response, (StatusCode, &'static str)> {
    let storyboards = state.storyboards.lock().map_err(|_| LOCKED)?;
    let mut rows = Vec::new();
    for storyboard in storyboards
        .records()
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "the storyboards could not be read"))?
    {
        rows.extend_from_slice(storyboard.first_64().as_bytes());
    }
    let body = Body::from(rows);
    let response = Response::new(body);
    Ok(response)
}

// A storyboard as a device made it, whole: kept under the id it carries, over the row that has that id, or after the
// last row when none has. Sent twice, it is kept once.
async fn post_storyboards(
    axum::extract::State(state): axum::extract::State<&'static State>,
    sent: axum::body::Bytes,
) -> Result<Response, (StatusCode, &'static str)> {
    if sent.len() != size_of::<Storyboard>() {
        return Err((StatusCode::BAD_REQUEST, "the body is not one storyboard"));
    }
    // A record is half a megabyte, so it is held on the heap: u64s, which sit where a record may sit.
    let mut held = vec![0u64; size_of::<Storyboard>() / 8];
    held.as_mut_bytes().copy_from_slice(&sent);
    let storyboard = Storyboard::mut_from_bytes(held.as_mut_bytes())
        .map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "a storyboard could not be made"))?;
    // A count past its list would read past the list, so such a record is refused.
    if storyboard.scenes_count as usize > storyboard.scenes.len()
        || storyboard.shots_count as usize > storyboard.shots.len()
        || storyboard.reel_count as usize > storyboard.reel.len()
        || storyboard.audio_tracks_count as usize > storyboard.audio_tracks.len()
        || storyboard.cuts_count as usize > storyboard.cuts.len()
        || storyboard.patchbay_count as usize > storyboard.patchbay.len()
        || storyboard.base_storyboards_count as usize > storyboard.base_storyboard_ids.len()
    {
        return Err((StatusCode::BAD_REQUEST, "a count is past its list"));
    }
    let mut storyboards = state.storyboards.lock().map_err(|_| LOCKED)?;
    let row = storyboards
        .records()
        .ok()
        .and_then(|kept| kept.iter().position(|kept| kept.id.bytes == storyboard.id.bytes));
    if let Some(row) = row {
        storyboards
            .set(row as u64 + 1, storyboard)
            .map_err(|_| (StatusCode::BAD_REQUEST, "the storyboard could not be kept"))?;
    } else {
        storyboards
            .append(storyboard)
            .map_err(|_| (StatusCode::INSUFFICIENT_STORAGE, "the storyboard could not be kept"))?;
    }
    let body = Body::empty();
    let response = Response::new(body);
    Ok(response)
}

// The scenes in use of the storyboard `id`, as Scene records, in order.
async fn get_scenes(
    axum::extract::State(state): axum::extract::State<&'static State>,
    Path(id): Path<String>,
) -> Result<Response, (StatusCode, &'static str)> {
    let storyboards = state.storyboards.lock().map_err(|_| LOCKED)?;
    let id = uuid::Uuid::parse_str(&id).map_err(|_| NO_STORYBOARD)?;
    let row = storyboards
        .records()
        .ok()
        .and_then(|kept| kept.iter().position(|kept| kept.id.bytes == *id.as_bytes()))
        .ok_or(NO_STORYBOARD)? as u64
        + 1;
    let storyboard = storyboards.id(row).ok().flatten().ok_or(NO_STORYBOARD)?;
    let rows = storyboard.scenes[..storyboard.scenes_count as usize].as_bytes().to_vec();
    let body = Body::from(rows);
    let response = Response::new(body);
    Ok(response)
}

// A new scene with the id its device gave it and nothing chosen, after the last one. Sent twice, it is made once.
async fn post_scenes(
    axum::extract::State(state): axum::extract::State<&'static State>,
    Path(id): Path<String>,
    Query(new): Query<NewScene>,
) -> Result<Response, (StatusCode, &'static str)> {
    let mut storyboards = state.storyboards.lock().map_err(|_| LOCKED)?;
    let id = uuid::Uuid::parse_str(&id).map_err(|_| NO_STORYBOARD)?;
    let row = storyboards
        .records()
        .ok()
        .and_then(|kept| kept.iter().position(|kept| kept.id.bytes == *id.as_bytes()))
        .ok_or(NO_STORYBOARD)? as u64
        + 1;
    let storyboard = storyboards.id_mut(row).ok().flatten().ok_or(NO_STORYBOARD)?;
    let at = storyboard.scenes_count as usize;
    let new_id = uuid::Uuid::parse_str(&new.id).map_err(|_| (StatusCode::BAD_REQUEST, "the id is not a UUID"))?;
    if storyboard.scenes[..at].iter().any(|scene| scene.id.bytes == *new_id.as_bytes()) {
        return Ok(Response::new(Body::empty()));
    }
    let scene = storyboard
        .scenes
        .get_mut(at)
        .ok_or((StatusCode::INSUFFICIENT_STORAGE, "the storyboard has no room for another scene"))?;
    scene.id.bytes = new_id.into_bytes();
    storyboard.scenes_count += 1;
    storyboard.materialise();
    let body = Body::empty();
    let response = Response::new(body);
    Ok(response)
}

// Where scene `index` is: one of EnvironmentSpec's ARCHETYPE_ consts, 0 for not chosen.
async fn patch_scenes_archetype(
    axum::extract::State(state): axum::extract::State<&'static State>,
    Path((id, index)): Path<(String, usize)>,
    Query(change): Query<ByteValue>,
) -> Result<Response, (StatusCode, &'static str)> {
    if change.value > EnvironmentSpec::ARCHETYPE_ABSTRACT_VOID {
        return Err((StatusCode::BAD_REQUEST, "the value is not one archetype takes"));
    }
    let mut storyboards = state.storyboards.lock().map_err(|_| LOCKED)?;
    let id = uuid::Uuid::parse_str(&id).map_err(|_| NO_STORYBOARD)?;
    let row = storyboards
        .records()
        .ok()
        .and_then(|kept| kept.iter().position(|kept| kept.id.bytes == *id.as_bytes()))
        .ok_or(NO_STORYBOARD)? as u64
        + 1;
    let storyboard = storyboards.id_mut(row).ok().flatten().ok_or(NO_STORYBOARD)?;
    let count = storyboard.scenes_count as usize;
    let scene = storyboard.scenes[..count]
        .get_mut(index)
        .ok_or((StatusCode::NOT_FOUND, "there is no scene at that place"))?;
    scene.world.environment.archetype = change.value;
    let body = Body::empty();
    let response = Response::new(body);
    Ok(response)
}

// The air of scene `index`: one of EnvironmentSpec's ATMOSPHERE_ consts, 0 for not chosen.
async fn patch_scenes_atmosphere(
    axum::extract::State(state): axum::extract::State<&'static State>,
    Path((id, index)): Path<(String, usize)>,
    Query(change): Query<ByteValue>,
) -> Result<Response, (StatusCode, &'static str)> {
    if change.value > EnvironmentSpec::ATMOSPHERE_ASH_FALL {
        return Err((StatusCode::BAD_REQUEST, "the value is not one atmosphere takes"));
    }
    let mut storyboards = state.storyboards.lock().map_err(|_| LOCKED)?;
    let id = uuid::Uuid::parse_str(&id).map_err(|_| NO_STORYBOARD)?;
    let row = storyboards
        .records()
        .ok()
        .and_then(|kept| kept.iter().position(|kept| kept.id.bytes == *id.as_bytes()))
        .ok_or(NO_STORYBOARD)? as u64
        + 1;
    let storyboard = storyboards.id_mut(row).ok().flatten().ok_or(NO_STORYBOARD)?;
    let count = storyboard.scenes_count as usize;
    let scene = storyboard.scenes[..count]
        .get_mut(index)
        .ok_or((StatusCode::NOT_FOUND, "there is no scene at that place"))?;
    scene.world.environment.atmosphere = change.value;
    let body = Body::empty();
    let response = Response::new(body);
    Ok(response)
}

// The light of scene `index`: one of EnvironmentSpec's LIGHTING_ consts, 0 for not chosen.
async fn patch_scenes_lighting(
    axum::extract::State(state): axum::extract::State<&'static State>,
    Path((id, index)): Path<(String, usize)>,
    Query(change): Query<ByteValue>,
) -> Result<Response, (StatusCode, &'static str)> {
    if change.value > EnvironmentSpec::LIGHTING_STROBE_PULSE {
        return Err((StatusCode::BAD_REQUEST, "the value is not one lighting takes"));
    }
    let mut storyboards = state.storyboards.lock().map_err(|_| LOCKED)?;
    let id = uuid::Uuid::parse_str(&id).map_err(|_| NO_STORYBOARD)?;
    let row = storyboards
        .records()
        .ok()
        .and_then(|kept| kept.iter().position(|kept| kept.id.bytes == *id.as_bytes()))
        .ok_or(NO_STORYBOARD)? as u64
        + 1;
    let storyboard = storyboards.id_mut(row).ok().flatten().ok_or(NO_STORYBOARD)?;
    let count = storyboard.scenes_count as usize;
    let scene = storyboard.scenes[..count]
        .get_mut(index)
        .ok_or((StatusCode::NOT_FOUND, "there is no scene at that place"))?;
    scene.world.environment.lighting = change.value;
    let body = Body::empty();
    let response = Response::new(body);
    Ok(response)
}

// The shots in use of the storyboard `id`, as ShotNode records, in order.
async fn get_shots(
    axum::extract::State(state): axum::extract::State<&'static State>,
    Path(id): Path<String>,
) -> Result<Response, (StatusCode, &'static str)> {
    let storyboards = state.storyboards.lock().map_err(|_| LOCKED)?;
    let id = uuid::Uuid::parse_str(&id).map_err(|_| NO_STORYBOARD)?;
    let row = storyboards
        .records()
        .ok()
        .and_then(|kept| kept.iter().position(|kept| kept.id.bytes == *id.as_bytes()))
        .ok_or(NO_STORYBOARD)? as u64
        + 1;
    let storyboard = storyboards.id(row).ok().flatten().ok_or(NO_STORYBOARD)?;
    let rows = storyboard.shots[..storyboard.shots_count as usize].as_bytes().to_vec();
    let body = Body::from(rows);
    let response = Response::new(body);
    Ok(response)
}

// A new shot with the id its device gave it, filming scene `scene`, nothing chosen, after the last one. Sent twice, it
// is made once.
async fn post_shots(
    axum::extract::State(state): axum::extract::State<&'static State>,
    Path(id): Path<String>,
    Query(new): Query<NewShot>,
) -> Result<Response, (StatusCode, &'static str)> {
    let mut storyboards = state.storyboards.lock().map_err(|_| LOCKED)?;
    let id = uuid::Uuid::parse_str(&id).map_err(|_| NO_STORYBOARD)?;
    let row = storyboards
        .records()
        .ok()
        .and_then(|kept| kept.iter().position(|kept| kept.id.bytes == *id.as_bytes()))
        .ok_or(NO_STORYBOARD)? as u64
        + 1;
    let storyboard = storyboards.id_mut(row).ok().flatten().ok_or(NO_STORYBOARD)?;
    let scene_id = storyboard.scenes[..storyboard.scenes_count as usize]
        .get(new.scene)
        .ok_or((StatusCode::NOT_FOUND, "there is no scene at that place"))?
        .id
        .bytes;
    let at = storyboard.shots_count as usize;
    let new_id = uuid::Uuid::parse_str(&new.id).map_err(|_| (StatusCode::BAD_REQUEST, "the id is not a UUID"))?;
    if storyboard.shots[..at].iter().any(|shot| shot.id.bytes == *new_id.as_bytes()) {
        return Ok(Response::new(Body::empty()));
    }
    let shot = storyboard
        .shots
        .get_mut(at)
        .ok_or((StatusCode::INSUFFICIENT_STORAGE, "the storyboard has no room for another shot"))?;
    shot.id.bytes = new_id.into_bytes();
    shot.scene_id.bytes = scene_id;
    storyboard.shots_count += 1;
    storyboard.materialise();
    let body = Body::empty();
    let response = Response::new(body);
    Ok(response)
}

// The framing of shot `index`: one of ShotNode's SCALE_ consts, 0 for not chosen.
async fn patch_shots_scale(
    axum::extract::State(state): axum::extract::State<&'static State>,
    Path((id, index)): Path<(String, usize)>,
    Query(change): Query<ByteValue>,
) -> Result<Response, (StatusCode, &'static str)> {
    if change.value > ShotNode::SCALE_EXTREME_WIDE {
        return Err((StatusCode::BAD_REQUEST, "the value is not one scale takes"));
    }
    let mut storyboards = state.storyboards.lock().map_err(|_| LOCKED)?;
    let id = uuid::Uuid::parse_str(&id).map_err(|_| NO_STORYBOARD)?;
    let row = storyboards
        .records()
        .ok()
        .and_then(|kept| kept.iter().position(|kept| kept.id.bytes == *id.as_bytes()))
        .ok_or(NO_STORYBOARD)? as u64
        + 1;
    let storyboard = storyboards.id_mut(row).ok().flatten().ok_or(NO_STORYBOARD)?;
    let count = storyboard.shots_count as usize;
    let shot = storyboard.shots[..count]
        .get_mut(index)
        .ok_or((StatusCode::NOT_FOUND, "there is no shot at that place"))?;
    shot.scale = change.value;
    let body = Body::empty();
    let response = Response::new(body);
    Ok(response)
}

// The camera angle of shot `index`: one of ShotNode's ANGLE_ consts, 0 for not chosen.
async fn patch_shots_angle(
    axum::extract::State(state): axum::extract::State<&'static State>,
    Path((id, index)): Path<(String, usize)>,
    Query(change): Query<ByteValue>,
) -> Result<Response, (StatusCode, &'static str)> {
    if change.value > ShotNode::ANGLE_DUTCH_ROLL {
        return Err((StatusCode::BAD_REQUEST, "the value is not one angle takes"));
    }
    let mut storyboards = state.storyboards.lock().map_err(|_| LOCKED)?;
    let id = uuid::Uuid::parse_str(&id).map_err(|_| NO_STORYBOARD)?;
    let row = storyboards
        .records()
        .ok()
        .and_then(|kept| kept.iter().position(|kept| kept.id.bytes == *id.as_bytes()))
        .ok_or(NO_STORYBOARD)? as u64
        + 1;
    let storyboard = storyboards.id_mut(row).ok().flatten().ok_or(NO_STORYBOARD)?;
    let count = storyboard.shots_count as usize;
    let shot = storyboard.shots[..count]
        .get_mut(index)
        .ok_or((StatusCode::NOT_FOUND, "there is no shot at that place"))?;
    shot.angle = change.value;
    let body = Body::empty();
    let response = Response::new(body);
    Ok(response)
}

// The composition of shot `index`: one of ShotNode's COMP_ consts, 0 for not chosen.
async fn patch_shots_composition(
    axum::extract::State(state): axum::extract::State<&'static State>,
    Path((id, index)): Path<(String, usize)>,
    Query(change): Query<ByteValue>,
) -> Result<Response, (StatusCode, &'static str)> {
    if change.value > ShotNode::COMP_LEADING_LINES {
        return Err((StatusCode::BAD_REQUEST, "the value is not one composition takes"));
    }
    let mut storyboards = state.storyboards.lock().map_err(|_| LOCKED)?;
    let id = uuid::Uuid::parse_str(&id).map_err(|_| NO_STORYBOARD)?;
    let row = storyboards
        .records()
        .ok()
        .and_then(|kept| kept.iter().position(|kept| kept.id.bytes == *id.as_bytes()))
        .ok_or(NO_STORYBOARD)? as u64
        + 1;
    let storyboard = storyboards.id_mut(row).ok().flatten().ok_or(NO_STORYBOARD)?;
    let count = storyboard.shots_count as usize;
    let shot = storyboard.shots[..count]
        .get_mut(index)
        .ok_or((StatusCode::NOT_FOUND, "there is no shot at that place"))?;
    shot.composition = change.value;
    let body = Body::empty();
    let response = Response::new(body);
    Ok(response)
}

// The camera movement of shot `index`: one of ShotNode's RIG_ consts, 0 for not chosen.
async fn patch_shots_rig(
    axum::extract::State(state): axum::extract::State<&'static State>,
    Path((id, index)): Path<(String, usize)>,
    Query(change): Query<ByteValue>,
) -> Result<Response, (StatusCode, &'static str)> {
    if change.value > ShotNode::RIG_WHIP_PAN {
        return Err((StatusCode::BAD_REQUEST, "the value is not one rig takes"));
    }
    let mut storyboards = state.storyboards.lock().map_err(|_| LOCKED)?;
    let id = uuid::Uuid::parse_str(&id).map_err(|_| NO_STORYBOARD)?;
    let row = storyboards
        .records()
        .ok()
        .and_then(|kept| kept.iter().position(|kept| kept.id.bytes == *id.as_bytes()))
        .ok_or(NO_STORYBOARD)? as u64
        + 1;
    let storyboard = storyboards.id_mut(row).ok().flatten().ok_or(NO_STORYBOARD)?;
    let count = storyboard.shots_count as usize;
    let shot = storyboard.shots[..count]
        .get_mut(index)
        .ok_or((StatusCode::NOT_FOUND, "there is no shot at that place"))?;
    shot.rig = change.value;
    let body = Body::empty();
    let response = Response::new(body);
    Ok(response)
}

// The free text of shot `index`: as much of it as fits, cut where a letter ends.
async fn patch_shots_override_intent(
    axum::extract::State(state): axum::extract::State<&'static State>,
    Path((id, index)): Path<(String, usize)>,
    Query(change): Query<TextValue>,
) -> Result<Response, (StatusCode, &'static str)> {
    let mut storyboards = state.storyboards.lock().map_err(|_| LOCKED)?;
    let id = uuid::Uuid::parse_str(&id).map_err(|_| NO_STORYBOARD)?;
    let row = storyboards
        .records()
        .ok()
        .and_then(|kept| kept.iter().position(|kept| kept.id.bytes == *id.as_bytes()))
        .ok_or(NO_STORYBOARD)? as u64
        + 1;
    let storyboard = storyboards.id_mut(row).ok().flatten().ok_or(NO_STORYBOARD)?;
    let count = storyboard.shots_count as usize;
    let shot = storyboard.shots[..count]
        .get_mut(index)
        .ok_or((StatusCode::NOT_FOUND, "there is no shot at that place"))?;
    let text = change.value.as_bytes();
    let mut fits = text.len().min(shot.override_intent.len());
    while fits > 0 && fits < text.len() && text[fits] & 0xC0 == 0x80 {
        fits -= 1;
    }
    shot.override_intent.fill(0);
    shot.override_intent[..fits].copy_from_slice(&text[..fits]);
    let body = Body::empty();
    let response = Response::new(body);
    Ok(response)
}

// The reel slots in use of the storyboard `id`, as ReelSlot records, in the order they were placed.
async fn get_reel(
    axum::extract::State(state): axum::extract::State<&'static State>,
    Path(id): Path<String>,
) -> Result<Response, (StatusCode, &'static str)> {
    let storyboards = state.storyboards.lock().map_err(|_| LOCKED)?;
    let id = uuid::Uuid::parse_str(&id).map_err(|_| NO_STORYBOARD)?;
    let row = storyboards
        .records()
        .ok()
        .and_then(|kept| kept.iter().position(|kept| kept.id.bytes == *id.as_bytes()))
        .ok_or(NO_STORYBOARD)? as u64
        + 1;
    let storyboard = storyboards.id(row).ok().flatten().ok_or(NO_STORYBOARD)?;
    let rows = storyboard.reel[..storyboard.reel_count as usize].as_bytes().to_vec();
    let body = Body::from(rows);
    let response = Response::new(body);
    Ok(response)
}

// Shot `shot` placed on the master clock, on the first picture track, in reel slot `index`: the place after the last
// slot makes a new one, a place in use is written over. Sent twice, it is placed once.
async fn post_reel(
    axum::extract::State(state): axum::extract::State<&'static State>,
    Path(id): Path<String>,
    Query(new): Query<NewSlot>,
) -> Result<Response, (StatusCode, &'static str)> {
    if new.duration_ms == 0 {
        return Err((StatusCode::BAD_REQUEST, "the value is not one duration_ms takes"));
    }
    let mut storyboards = state.storyboards.lock().map_err(|_| LOCKED)?;
    let id = uuid::Uuid::parse_str(&id).map_err(|_| NO_STORYBOARD)?;
    let row = storyboards
        .records()
        .ok()
        .and_then(|kept| kept.iter().position(|kept| kept.id.bytes == *id.as_bytes()))
        .ok_or(NO_STORYBOARD)? as u64
        + 1;
    let storyboard = storyboards.id_mut(row).ok().flatten().ok_or(NO_STORYBOARD)?;
    let shot_id = storyboard.shots[..storyboard.shots_count as usize]
        .get(new.shot)
        .ok_or((StatusCode::NOT_FOUND, "there is no shot at that place"))?
        .id
        .bytes;
    let count = storyboard.reel_count as usize;
    if new.index > count {
        return Err((StatusCode::NOT_FOUND, "there is no reel slot before that place"));
    }
    let slot = storyboard
        .reel
        .get_mut(new.index)
        .ok_or((StatusCode::INSUFFICIENT_STORAGE, "the reel has no room for another slot"))?;
    slot.reel_start_ms = new.reel_start_ms;
    slot.duration_ms = new.duration_ms;
    slot.shot_id.bytes = shot_id;
    if new.index == count {
        storyboard.reel_count += 1;
        storyboard.materialise();
    }
    let body = Body::empty();
    let response = Response::new(body);
    Ok(response)
}

// Where reel slot `index` starts on the master clock, in ms.
async fn patch_reel_reel_start_ms(
    axum::extract::State(state): axum::extract::State<&'static State>,
    Path((id, index)): Path<(String, usize)>,
    Query(change): Query<NumberValue>,
) -> Result<Response, (StatusCode, &'static str)> {
    let mut storyboards = state.storyboards.lock().map_err(|_| LOCKED)?;
    let id = uuid::Uuid::parse_str(&id).map_err(|_| NO_STORYBOARD)?;
    let row = storyboards
        .records()
        .ok()
        .and_then(|kept| kept.iter().position(|kept| kept.id.bytes == *id.as_bytes()))
        .ok_or(NO_STORYBOARD)? as u64
        + 1;
    let storyboard = storyboards.id_mut(row).ok().flatten().ok_or(NO_STORYBOARD)?;
    let count = storyboard.reel_count as usize;
    let slot = storyboard.reel[..count]
        .get_mut(index)
        .ok_or((StatusCode::NOT_FOUND, "there is no reel slot at that place"))?;
    slot.reel_start_ms = change.value;
    let body = Body::empty();
    let response = Response::new(body);
    Ok(response)
}

// How long reel slot `index` runs on the master clock, in ms: never nothing.
async fn patch_reel_duration_ms(
    axum::extract::State(state): axum::extract::State<&'static State>,
    Path((id, index)): Path<(String, usize)>,
    Query(change): Query<NumberValue>,
) -> Result<Response, (StatusCode, &'static str)> {
    if change.value == 0 {
        return Err((StatusCode::BAD_REQUEST, "the value is not one duration_ms takes"));
    }
    let mut storyboards = state.storyboards.lock().map_err(|_| LOCKED)?;
    let id = uuid::Uuid::parse_str(&id).map_err(|_| NO_STORYBOARD)?;
    let row = storyboards
        .records()
        .ok()
        .and_then(|kept| kept.iter().position(|kept| kept.id.bytes == *id.as_bytes()))
        .ok_or(NO_STORYBOARD)? as u64
        + 1;
    let storyboard = storyboards.id_mut(row).ok().flatten().ok_or(NO_STORYBOARD)?;
    let count = storyboard.reel_count as usize;
    let slot = storyboard.reel[..count]
        .get_mut(index)
        .ok_or((StatusCode::NOT_FOUND, "there is no reel slot at that place"))?;
    slot.duration_ms = change.value;
    let body = Body::empty();
    let response = Response::new(body);
    Ok(response)
}

// The audio tracks in use of the storyboard `id`, as AudioTrack records, in order.
async fn get_audio_tracks(
    axum::extract::State(state): axum::extract::State<&'static State>,
    Path(id): Path<String>,
) -> Result<Response, (StatusCode, &'static str)> {
    let storyboards = state.storyboards.lock().map_err(|_| LOCKED)?;
    let id = uuid::Uuid::parse_str(&id).map_err(|_| NO_STORYBOARD)?;
    let row = storyboards
        .records()
        .ok()
        .and_then(|kept| kept.iter().position(|kept| kept.id.bytes == *id.as_bytes()))
        .ok_or(NO_STORYBOARD)? as u64
        + 1;
    let storyboard = storyboards.id(row).ok().flatten().ok_or(NO_STORYBOARD)?;
    let rows = storyboard.audio_tracks[..storyboard.audio_tracks_count as usize].as_bytes().to_vec();
    let body = Body::from(rows);
    let response = Response::new(body);
    Ok(response)
}

// The cuts in use of the storyboard `id`, as CutTransition records, in order.
async fn get_cuts(
    axum::extract::State(state): axum::extract::State<&'static State>,
    Path(id): Path<String>,
) -> Result<Response, (StatusCode, &'static str)> {
    let storyboards = state.storyboards.lock().map_err(|_| LOCKED)?;
    let id = uuid::Uuid::parse_str(&id).map_err(|_| NO_STORYBOARD)?;
    let row = storyboards
        .records()
        .ok()
        .and_then(|kept| kept.iter().position(|kept| kept.id.bytes == *id.as_bytes()))
        .ok_or(NO_STORYBOARD)? as u64
        + 1;
    let storyboard = storyboards.id(row).ok().flatten().ok_or(NO_STORYBOARD)?;
    let rows = storyboard.cuts[..storyboard.cuts_count as usize].as_bytes().to_vec();
    let body = Body::from(rows);
    let response = Response::new(body);
    Ok(response)
}

// How shot `from` joins shot `to`: the cut between the two gets `operator`, and is made when there is none yet.
async fn post_cuts(
    axum::extract::State(state): axum::extract::State<&'static State>,
    Path(id): Path<String>,
    Query(new): Query<NewCut>,
) -> Result<Response, (StatusCode, &'static str)> {
    if new.operator > CutTransition::OP_INTELLECTUAL_METAPHOR_CUT {
        return Err((StatusCode::BAD_REQUEST, "the value is not one operator takes"));
    }
    let mut storyboards = state.storyboards.lock().map_err(|_| LOCKED)?;
    let id = uuid::Uuid::parse_str(&id).map_err(|_| NO_STORYBOARD)?;
    let row = storyboards
        .records()
        .ok()
        .and_then(|kept| kept.iter().position(|kept| kept.id.bytes == *id.as_bytes()))
        .ok_or(NO_STORYBOARD)? as u64
        + 1;
    let storyboard = storyboards.id_mut(row).ok().flatten().ok_or(NO_STORYBOARD)?;
    let shots = &storyboard.shots[..storyboard.shots_count as usize];
    let from = shots.get(new.from).ok_or((StatusCode::NOT_FOUND, "there is no shot at that place"))?.id.bytes;
    let to = shots.get(new.to).ok_or((StatusCode::NOT_FOUND, "there is no shot at that place"))?.id.bytes;
    let count = storyboard.cuts_count as usize;
    let at = storyboard.cuts[..count]
        .iter()
        .position(|cut| cut.from_shot.bytes == from && cut.to_shot.bytes == to)
        .unwrap_or(count);
    let cut = storyboard
        .cuts
        .get_mut(at)
        .ok_or((StatusCode::INSUFFICIENT_STORAGE, "the storyboard has no room for another cut"))?;
    cut.from_shot.bytes = from;
    cut.to_shot.bytes = to;
    cut.operator = new.operator;
    if at == count {
        storyboard.cuts_count += 1;
        storyboard.materialise();
    }
    let body = Body::empty();
    let response = Response::new(body);
    Ok(response)
}
