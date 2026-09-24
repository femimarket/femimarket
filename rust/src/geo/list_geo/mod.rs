pub mod handle;
pub mod route;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct GeoListGeo {
    pub country: [u8; 2],
    pub id: [u8; 10],
    pub lat: f64,
    pub long: f64,
}
