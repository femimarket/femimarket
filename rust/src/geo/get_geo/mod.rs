pub mod handle;
pub mod route;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct GeoGetGeo {
    pub country: [u8; 2],
    pub id: [u8; 10],
}
