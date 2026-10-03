pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct GeoListTracker {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    pub user_id: u64,
    pub lat: f64,
    pub long: f64,
    pub timestamp: i64,
    _pad: [u8; 16],
}
impl GeoListTracker {
    pub const OP_NONE: u8 = 0;
    pub const OP_EQ: u8 = 1;
    pub const OP_GT: u8 = 2;
    pub const OP_GTE: u8 = 3;
    pub const OP_LT: u8 = 4;
    pub const OP_LTE: u8 = 5;
    pub const FIELD_ID: u32 = 0;
    pub const FIELD_USER_ID: u32 = 1;
    pub const FIELD_LAT: u32 = 2;
    pub const FIELD_LONG: u32 = 3;
    pub const FIELD_TIMESTAMP: u32 = 4;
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
            && Self::passes(ops, Self::FIELD_LAT, self.lat, wanted.lat)
            && Self::passes(ops, Self::FIELD_LONG, self.long, wanted.long)
            && Self::passes(ops, Self::FIELD_TIMESTAMP, self.timestamp, wanted.timestamp)
    }
    pub fn list_tracker(&mut self) {}
    pub fn post_list_tracker(&mut self) {}
    pub fn put_list_tracker(&mut self) {}
    pub fn patch_list_tracker_user_id(&mut self) {}
    pub fn patch_list_tracker_lat(&mut self) {}
    pub fn patch_list_tracker_long(&mut self) {}
    pub fn patch_list_tracker_timestamp(&mut self) {}
}
pub const KIND_GEO_LIST_TRACKER: u8 = 33;
