pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct UiAstToHclDto {
    _pad: [u8; 64],
}
