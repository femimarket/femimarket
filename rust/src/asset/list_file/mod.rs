pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct AssetListFile {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    pub user_id: u64,
    pub asset_type: u8,
    pub mime: u8,
    pub permission: u8,
    _pad: [u8; 37],
}
impl AssetListFile {
    pub const PERMISSION_OWNER: u8 = 0;
    pub const PERMISSION_STAFF: u8 = 1;
    pub const PERMISSION_PUBLIC: u8 = 2;
    pub const PERMISSION_PASSWORD: u8 = 3;
    pub const ASSET_TYPE_AUDIO: u8 = 0;
    pub const ASSET_TYPE_IMAGE: u8 = 1;
    pub const ASSET_TYPE_VIDEO: u8 = 2;
    pub const ASSET_TYPE_TEXT: u8 = 3;
    pub const ASSET_TYPE_APPLICATION: u8 = 4;
    pub const MIME_AUDIO_MP3: u8 = 0;
    pub const MIME_IMAGE_PNG: u8 = 1;
    pub const MIME_IMAGE_JPG: u8 = 2;
    pub const MIME_TEXT_PLAIN: u8 = 3;
    pub const MIME_APPLICATION_PDF: u8 = 4;
    pub const MIME_VIDEO_MP4: u8 = 5;
    pub const MIME_HCL: u8 = 6;
    pub const MIME_TEXT_HTML: u8 = 7;
    pub const OP_NONE: u8 = 0;
    pub const OP_EQ: u8 = 1;
    pub const OP_GT: u8 = 2;
    pub const OP_GTE: u8 = 3;
    pub const OP_LT: u8 = 4;
    pub const OP_LTE: u8 = 5;
    pub const FIELD_ID: u32 = 0;
    pub const FIELD_USER_ID: u32 = 1;
    pub const FIELD_ASSET_TYPE: u32 = 2;
    pub const FIELD_MIME: u32 = 3;
    pub const FIELD_PERMISSION: u32 = 4;
    pub fn passes<T: PartialOrd>(ops: u64, field: u32, actual: T, wanted: T) -> bool {
        match ((ops >> (3 * field)) & 7) as u8 {
            Self::OP_NONE => true,
            Self::OP_EQ => actual == wanted,
            Self::OP_GT => actual > wanted,
            Self::OP_GTE => actual >= wanted,
            Self::OP_LT => actual < wanted,
            Self::OP_LTE => actual <= wanted,
            _ => false,
        }
    }
    pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
        Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
            && Self::passes(ops, Self::FIELD_USER_ID, self.user_id, wanted.user_id)
            && Self::passes(
                ops,
                Self::FIELD_ASSET_TYPE,
                self.asset_type,
                wanted.asset_type,
            ) && Self::passes(ops, Self::FIELD_MIME, self.mime, wanted.mime)
            && Self::passes(
                ops,
                Self::FIELD_PERMISSION,
                self.permission,
                wanted.permission,
            )
    }
    pub fn file_name<'a>(
        &self,
        bytes: &'a mut [u8; 24],
    ) -> Result<&'a str, &'static str> {
        let ext = match self.mime {
            Self::MIME_AUDIO_MP3 => "mp3",
            Self::MIME_IMAGE_PNG => "png",
            Self::MIME_IMAGE_JPG => "jpg",
            Self::MIME_TEXT_PLAIN => "txt",
            Self::MIME_APPLICATION_PDF => "pdf",
            Self::MIME_VIDEO_MP4 => "mp4",
            Self::MIME_HCL => "hcl",
            Self::MIME_TEXT_HTML => "html",
            _ => return Err("the file's mime is not known"),
        };
        let mut unwritten = &mut bytes[..];
        std::io::Write::write_fmt(&mut unwritten, format_args!("{}.{}", self.id, ext))
            .map_err(|_| "the file name is longer than 24 bytes")?;
        let written = 24 - unwritten.len();
        std::str::from_utf8(&bytes[..written]).map_err(|_| "the file name is not utf-8")
    }
    pub fn list_file(&mut self) {}
    pub fn post_list_file(&mut self) {}
    pub fn put_list_file(&mut self) {}
    pub fn patch_list_file_user_id(&mut self) {}
    pub fn patch_list_file_asset_type(&mut self) {}
    pub fn patch_list_file_mime(&mut self) {}
    pub fn patch_list_file_permission(&mut self) {}
}
pub const KIND_ASSET_LIST_FILE: u8 = 8;
