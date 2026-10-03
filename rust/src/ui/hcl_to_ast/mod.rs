pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct UiHclToAstDto {
    _pad: [u8; 64],
}
