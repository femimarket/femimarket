pub mod handle;
pub mod route;

#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct HistoryLog {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    pub target_id: u64,
    pub root_id: u64,
    pub created_at: u32,
    pub target_kind: u16,
    pub reason: [u8; 26],
}

pub const KIND_HISTORY_LOG: u8 = 14;
