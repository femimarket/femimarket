pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct CareListTravel {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    pub from_user_id: u64,
    pub to_user_id: u64,
    pub car: u8,
    pub bike: u8,
    pub walk: u8,
    pub transit: u8,
    _pad: [u8; 28],
}
impl CareListTravel {
    pub const OP_NONE: u8 = 0;
    pub const OP_EQ: u8 = 1;
    pub const OP_GT: u8 = 2;
    pub const OP_GTE: u8 = 3;
    pub const OP_LT: u8 = 4;
    pub const OP_LTE: u8 = 5;
    pub const FIELD_ID: u32 = 0;
    pub const FIELD_FROM_USER_ID: u32 = 1;
    pub const FIELD_TO_USER_ID: u32 = 2;
    pub const FIELD_CAR: u32 = 3;
    pub const FIELD_BIKE: u32 = 4;
    pub const FIELD_WALK: u32 = 5;
    pub const FIELD_TRANSIT: u32 = 6;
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
            && Self::passes(
                ops,
                Self::FIELD_FROM_USER_ID,
                self.from_user_id,
                wanted.from_user_id,
            )
            && Self::passes(
                ops,
                Self::FIELD_TO_USER_ID,
                self.to_user_id,
                wanted.to_user_id,
            )
            && Self::passes(ops, Self::FIELD_CAR, self.car, wanted.car)
            && Self::passes(ops, Self::FIELD_BIKE, self.bike, wanted.bike)
            && Self::passes(ops, Self::FIELD_WALK, self.walk, wanted.walk)
            && Self::passes(ops, Self::FIELD_TRANSIT, self.transit, wanted.transit)
    }
    pub fn list_travel(&mut self) {}
    pub fn post_list_travel(&mut self) {}
    pub fn put_list_travel(&mut self) {}
    pub fn patch_list_travel_from_user_id(&mut self) {}
    pub fn patch_list_travel_to_user_id(&mut self) {}
    pub fn patch_list_travel_car(&mut self) {}
    pub fn patch_list_travel_bike(&mut self) {}
    pub fn patch_list_travel_walk(&mut self) {}
    pub fn patch_list_travel_transit(&mut self) {}
}
pub const KIND_CARE_LIST_TRAVEL: u8 = 29;
