use crate::asset::list_file::AssetListFile;
use crate::asset::list_file::KIND_ASSET_LIST_FILE;
use crate::db_service::DbService;
use crate::music::extract_asset::MusicExtractAssetDto;
use id3::TagLike;
pub mod command;
pub use self::command::command;
