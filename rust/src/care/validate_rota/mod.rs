pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct CareValidateRotaDto {
    /// 1 saves the rota and its shifts after a validation that passes, 0 validates only
    pub save: u8,
    _pad: [u8; 63],
}
impl CareValidateRotaDto {
    pub const SAVE_FALSE: u8 = 0;
    pub const SAVE_TRUE: u8 = 1;
    pub const MAX_BYTES: usize = 224_000;
}
