pub mod handle;
pub mod route;

#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct MusicListAssetLink {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    pub a_id: u64,
    pub b_id: u64,
    _pad: [u8; 32],
}

impl MusicListAssetLink {
    pub const OP_NONE: u8 = 0;
    pub const OP_EQ: u8 = 1;
    pub const OP_GT: u8 = 2;
    pub const OP_GTE: u8 = 3;
    pub const OP_LT: u8 = 4;
    pub const OP_LTE: u8 = 5;

    pub const FIELD_ID: u32 = 0;
    pub const FIELD_A_ID: u32 = 1;
    pub const FIELD_B_ID: u32 = 2;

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
            && Self::passes(ops, Self::FIELD_A_ID, self.a_id, wanted.a_id)
            && Self::passes(ops, Self::FIELD_B_ID, self.b_id, wanted.b_id)
    }

    pub fn list_asset_link(&mut self) {}

    pub fn post_list_asset_link(&mut self) {}

    pub fn put_list_asset_link(&mut self) {}

    pub fn patch_list_asset_link_a_id(&mut self) {}

    pub fn patch_list_asset_link_b_id(&mut self) {}
}

pub const KIND_MUSIC_LIST_ASSET_LINK: u8 = 12;
