use crate::asset::list_file::AssetListFile;
use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::asset::list_file::KIND_ASSET_LIST_FILE;
pub const STAMP: [u8; 8] = *b"asset_id";
pub mod screen_id;
pub use self::screen_id::screen_id;
pub const PNG_END: [u8; 12] = [
    0, 0, 0, 0, b'I', b'E', b'N', b'D', 0xAE, 0x42, 0x60, 0x82,
];
pub const JPG_END: [u8; 2] = [0xFF, 0xD9];
pub mod mime;
pub use self::mime::mime;
pub mod command;
pub use self::command::command;
