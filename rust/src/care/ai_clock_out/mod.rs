pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct CareAiClockOutDto {
    /// the carer's clock-out chat; the carer's reply on it holds what they said
    pub post_id: u64,
    pub shift_id: u64,
    pub lat: f64,
    pub lon: f64,
    /// a photo of the carer; 0 for none
    pub photo_asset_id: u64,
    _pad: [u8; 24],
}
