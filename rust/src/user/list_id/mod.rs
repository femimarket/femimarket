pub mod handle;
pub mod route;

#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct UserListId {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    pub user_type: u8,
    pub password: [u8; 32],
    _pad: [u8; 15],
}

impl UserListId {
    pub const USER_TYPE_SERVICE_USER: u8 = 0;
    pub const USER_TYPE_STAFF: u8 = 1;
    pub const USER_TYPE_CANDIDATE: u8 = 2;
    pub const USER_TYPE_MANAGEMENT: u8 = 3;
    pub const USER_TYPE_COMPANY: u8 = 4;

    pub const MASK_USER_TYPE_SERVICE_USER: u8 = 1 << Self::USER_TYPE_SERVICE_USER;
    pub const MASK_USER_TYPE_STAFF: u8 = 1 << Self::USER_TYPE_STAFF;
    pub const MASK_USER_TYPE_CANDIDATE: u8 = 1 << Self::USER_TYPE_CANDIDATE;
    pub const MASK_USER_TYPE_MANAGEMENT: u8 = 1 << Self::USER_TYPE_MANAGEMENT;
    pub const MASK_USER_TYPE_COMPANY: u8 = 1 << Self::USER_TYPE_COMPANY;

    pub const OP_NONE: u8 = 0;
    pub const OP_EQ: u8 = 1;
    pub const OP_GT: u8 = 2;
    pub const OP_GTE: u8 = 3;
    pub const OP_LT: u8 = 4;
    pub const OP_LTE: u8 = 5;

    pub const FIELD_ID: u32 = 0;
    pub const FIELD_USER_TYPE: u32 = 1;
    pub const FIELD_PASSWORD: u32 = 2;

    pub fn passes<T: PartialOrd>(ops: u64, field: u32, actual: T, wanted: T) -> bool {
        match ((ops >> (3 * field)) & 7) as u8 {
            Self::OP_NONE => true,
            Self::OP_EQ => actual == wanted,
            _ if field == Self::FIELD_PASSWORD => false,
            Self::OP_GT => actual > wanted,
            Self::OP_GTE => actual >= wanted,
            Self::OP_LT => actual < wanted,
            Self::OP_LTE => actual <= wanted,
            _ => false,
        }
    }

    pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
        Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
            && Self::passes(ops, Self::FIELD_USER_TYPE, self.user_type, wanted.user_type)
            && Self::passes(ops, Self::FIELD_PASSWORD, self.password, wanted.password)
    }

    pub fn list_id(&mut self) {
        self.password = [0; 32];
    }

    pub fn post_list_id(&mut self) {}

    pub fn put_list_id(&mut self) {}

    pub fn patch_list_id_user_type(&mut self) {}

    pub fn patch_list_id_password(&mut self) {}
}

pub const KIND_USER_LIST_ID: u8 = 18;
