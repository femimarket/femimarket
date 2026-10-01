use id3::TagLike;
use crate::asset::list_file::AssetListFile;
use crate::db_service::DbService;
use crate::music::extract_asset::MusicExtractAssetDto;
use crate::asset::list_file::KIND_ASSET_LIST_FILE;
pub mod command;
pub use self::command::command;
