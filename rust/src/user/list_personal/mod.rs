pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct UserListPersonal {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    pub user_id: u64,
    pub date_of_birth: u16,
    pub gender: u8,
    pub first_name: [u8; 12],
    pub last_name: [u8; 12],
    _pad: [u8; 13],
}
impl UserListPersonal {
    pub const GENDER_FEMALE: u8 = 0;
    pub const GENDER_MALE: u8 = 1;
    pub const DATE_OF_BIRTH_YEAR_FROM: u16 = 1900;
    pub const SHIFT_DATE_OF_BIRTH_MONTH: u16 = 5;
    pub const SHIFT_DATE_OF_BIRTH_YEAR: u16 = 9;
    pub const MASK_DATE_OF_BIRTH_DAY: u16 = 0x1F;
    pub const MASK_DATE_OF_BIRTH_MONTH: u16 = 0xF << Self::SHIFT_DATE_OF_BIRTH_MONTH;
    pub const MASK_DATE_OF_BIRTH_YEAR: u16 = 0x7F << Self::SHIFT_DATE_OF_BIRTH_YEAR;
    pub const OP_NONE: u8 = 0;
    pub const OP_EQ: u8 = 1;
    pub const OP_GT: u8 = 2;
    pub const OP_GTE: u8 = 3;
    pub const OP_LT: u8 = 4;
    pub const OP_LTE: u8 = 5;
    pub const OP_STARTS_WITH: u8 = 6;
    pub const OP_CONTAINS: u8 = 7;
    pub const FIELD_ID: u32 = 0;
    pub const FIELD_USER_ID: u32 = 1;
    pub const FIELD_DATE_OF_BIRTH: u32 = 2;
    pub const FIELD_GENDER: u32 = 3;
    pub const FIELD_FIRST_NAME: u32 = 4;
    pub const FIELD_LAST_NAME: u32 = 5;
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
            Self::OP_STARTS_WITH => {
                actual[..actual_len].starts_with(&wanted[..wanted_len])
            }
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
            && Self::passes(ops, Self::FIELD_USER_ID, self.user_id, wanted.user_id)
            && Self::passes(
                ops,
                Self::FIELD_DATE_OF_BIRTH,
                self.date_of_birth,
                wanted.date_of_birth,
            ) && Self::passes(ops, Self::FIELD_GENDER, self.gender, wanted.gender)
            && Self::passes_text(
                ops,
                Self::FIELD_FIRST_NAME,
                &self.first_name,
                &wanted.first_name,
            )
            && Self::passes_text(
                ops,
                Self::FIELD_LAST_NAME,
                &self.last_name,
                &wanted.last_name,
            )
    }
    pub fn list_personal(&mut self) {}
    pub fn post_list_personal(&mut self) {}
    pub fn put_list_personal(&mut self) {}
    pub fn patch_list_personal_user_id(&mut self) {}
    pub fn patch_list_personal_date_of_birth(&mut self) {}
    pub fn patch_list_personal_gender(&mut self) {}
    pub fn patch_list_personal_first_name(&mut self) {}
    pub fn patch_list_personal_last_name(&mut self) {}
}
pub const KIND_USER_LIST_PERSONAL: u8 = 20;
