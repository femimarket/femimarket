pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct CareAiRotaDto {
    pub asset_id: u64,
    pub rota_id: u64,
    pub availability: u8,
    _pad: [u8; 47],
}
