pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct PaymentListPayment {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    /// who paid
    pub user_id: u64,
    /// what was paid for, such as a rules session
    pub b_id: u64,
    pub pence: u64,
    /// when the payment landed, UTC milliseconds
    pub timestamp: u64,
    /// paid up to this time, UTC milliseconds
    pub until: u64,
    _pad: [u8; 8],
}
impl PaymentListPayment {
    pub const OP_NONE: u8 = 0;
    pub const OP_EQ: u8 = 1;
    pub const OP_GT: u8 = 2;
    pub const OP_GTE: u8 = 3;
    pub const OP_LT: u8 = 4;
    pub const OP_LTE: u8 = 5;
    pub const FIELD_ID: u32 = 0;
    pub const FIELD_USER_ID: u32 = 1;
    pub const FIELD_B_ID: u32 = 2;
    pub const FIELD_PENCE: u32 = 3;
    pub const FIELD_TIMESTAMP: u32 = 4;
    pub const FIELD_UNTIL: u32 = 5;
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
            && Self::passes(ops, Self::FIELD_B_ID, self.b_id, wanted.b_id)
            && Self::passes(ops, Self::FIELD_PENCE, self.pence, wanted.pence)
            && Self::passes(ops, Self::FIELD_TIMESTAMP, self.timestamp, wanted.timestamp)
            && Self::passes(ops, Self::FIELD_UNTIL, self.until, wanted.until)
    }
    pub fn list_payment(&mut self) {}
    pub fn post_list_payment(&mut self) {}
    pub fn put_list_payment(&mut self) {}
    pub fn patch_list_payment_user_id(&mut self) {}
    pub fn patch_list_payment_b_id(&mut self) {}
    pub fn patch_list_payment_pence(&mut self) {}
    pub fn patch_list_payment_timestamp(&mut self) {}
    pub fn patch_list_payment_until(&mut self) {}
}
pub const KIND_PAYMENT_LIST_PAYMENT: u8 = 34;
