pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct LogListLog {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    pub asset_id: u64,
    pub password: [u8; 32],
    pub timestamp: i64,
}
impl LogListLog {
    pub const ENTRY_BYTES: usize = 2630;
    pub const ENTRY_WIDTHS: [usize; 17] = [
        13, 9, 20, 32, 7, 3, 6, 39, 118, 63, 255, 127, 511, 1023, 5, 255, 127,
    ];
    pub fn list_log(&mut self) {
        self.password = [0; 32];
    }
    pub const OP_NONE: u8 = 0u8;
    pub const OP_EQ: u8 = 1u8;
    pub const OP_GT: u8 = 2u8;
    pub const OP_GTE: u8 = 3u8;
    pub const OP_LT: u8 = 4u8;
    pub const OP_LTE: u8 = 5u8;
    pub const OP_STARTS_WITH: u8 = 6u8;
    pub const OP_CONTAINS: u8 = 7u8;
    pub const FIELD_ID: u32 = 0u32;
    pub const FIELD_ASSET_ID: u32 = 1u32;
    pub const FIELD_PASSWORD: u32 = 2u32;
    pub const FIELD_TIMESTAMP: u32 = 3u32;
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
    pub fn passes_text<const N: usize>(
        ops: u64,
        field: u32,
        actual: &[u8; N],
        wanted: &[u8; N],
    ) -> bool {
        let actual_len = match actual.iter().position(|byte| *byte == 0) {
            Some(len) => len,
            None => N,
        };
        let wanted_len = match wanted.iter().position(|byte| *byte == 0) {
            Some(len) => len,
            None => N,
        };
        match ((ops >> (3 * field)) & 7) as u8 {
            Self::OP_NONE => true,
            Self::OP_EQ => actual == wanted,
            Self::OP_STARTS_WITH => actual[..actual_len].starts_with(&wanted[..wanted_len]),
            Self::OP_CONTAINS => {
                wanted_len == 0
                    || actual[..actual_len]
                        .windows(wanted_len)
                        .any(|window| window == &wanted[..wanted_len])
            }
            _ => false,
        }
    }
    pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
        Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
            && Self::passes(ops, Self::FIELD_ASSET_ID, self.asset_id, wanted.asset_id)
            && Self::passes_text(ops, Self::FIELD_PASSWORD, &self.password, &wanted.password)
            && Self::passes(ops, Self::FIELD_TIMESTAMP, self.timestamp, wanted.timestamp)
    }
}
pub const KIND_LOG_LIST_LOG: u8 = 37;
