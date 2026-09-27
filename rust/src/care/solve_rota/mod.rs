pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct CareSolveRotaDto {
    pub id: u64,
    pub availability: u64,
    _pad: [u8; 48],
}
