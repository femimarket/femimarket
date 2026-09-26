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

pub const KIND_GEO_LIST_GEO: u8 = 7;
