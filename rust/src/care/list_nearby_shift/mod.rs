pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct CareListNearbyShiftDto {
    pub id: u64,
    pub min: u32,
    pub max: u32,
    pub postcode: [u8; 10],
    _pad: [u8; 38],
}
