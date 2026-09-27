pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct GeoListGeo {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    pub lat: f64,
    pub long: f64,
    pub country: [u8; 2],
    pub postcode: [u8; 10],
    _pad: [u8; 20],
}
impl GeoListGeo {
    pub const OP_NONE: u8 = 0;
    pub const OP_EQ: u8 = 1;
    pub const OP_GT: u8 = 2;
    pub const OP_GTE: u8 = 3;
    pub const OP_LT: u8 = 4;
    pub const OP_LTE: u8 = 5;
    pub const OP_STARTS_WITH: u8 = 6;
    pub const OP_CONTAINS: u8 = 7;
    pub const FIELD_ID: u32 = 0;
    pub const FIELD_LAT: u32 = 1;
    pub const FIELD_LONG: u32 = 2;
    pub const FIELD_COUNTRY: u32 = 3;
    pub const FIELD_POSTCODE: u32 = 4;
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
            && Self::passes(ops, Self::FIELD_LAT, self.lat, wanted.lat)
            && Self::passes(ops, Self::FIELD_LONG, self.long, wanted.long)
            && Self::passes_text(
                ops,
                Self::FIELD_COUNTRY,
                &self.country,
                &wanted.country,
            )
            && Self::passes_text(
                ops,
                Self::FIELD_POSTCODE,
                &self.postcode,
                &wanted.postcode,
            )
    }
    pub fn list_geo(&mut self) {}
    pub fn post_list_geo(&mut self) {}
    pub fn put_list_geo(&mut self) {}
    pub fn patch_list_geo_lat(&mut self) {}
    pub fn patch_list_geo_long(&mut self) {}
    pub fn patch_list_geo_country(&mut self) {}
    pub fn patch_list_geo_postcode(&mut self) {}
}
pub const KIND_GEO_LIST_GEO: u8 = 7;
