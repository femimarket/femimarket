pub mod handle;
pub mod route;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct GeoListGeo {
    pub id: u64,
    pub kind: u8,
    pub postcode: [u8; 10],
    pub country: [u8; 2],
    pub lat: f64,
    pub long: f64,
}

pub const KIND_GEO_LIST_GEO: u8 = 7;
