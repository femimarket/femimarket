pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct MusicListPart {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    pub line_id: u64,
    pub word_id: u64,
    /// https://gemini.google.com/share/d/1TpFryuqhFQoy6eHAh9aqWTCg-VXNS-na?usp=sharing
    pub sort: u64,
    /// seconds
    pub start: f64,
    /// seconds
    pub end: f64,
    _pad: [u8; 8],
}
impl MusicListPart {
    pub const OP_NONE: u8 = 0;
    pub const OP_EQ: u8 = 1;
    pub const OP_GT: u8 = 2;
    pub const OP_GTE: u8 = 3;
    pub const OP_LT: u8 = 4;
    pub const OP_LTE: u8 = 5;
    pub const FIELD_ID: u32 = 0;
    pub const FIELD_LINE_ID: u32 = 1;
    pub const FIELD_WORD_ID: u32 = 2;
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
            && Self::passes(ops, Self::FIELD_LINE_ID, self.line_id, wanted.line_id)
            && Self::passes(ops, Self::FIELD_WORD_ID, self.word_id, wanted.word_id)
    }
    pub fn list_part(&mut self) {}
    pub fn post_list_part(&mut self) {}
    pub fn put_list_part(&mut self) {}
    pub fn patch_list_part_line_id(&mut self) {}
    pub fn patch_list_part_word_id(&mut self) {}
    pub const FIELD_SORT: u32 = 3u32;
    pub const FIELD_START: u32 = 4u32;
    pub const FIELD_END: u32 = 5u32;
}
pub const KIND_MUSIC_LIST_PART: u8 = 16;
