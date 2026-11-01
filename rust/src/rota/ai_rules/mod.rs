pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct RotaAiRulesDto {
    /// the manager's rota chat; their reply on it holds what they said
    pub post_id: u64,
    _pad: [u8; 56],
}
