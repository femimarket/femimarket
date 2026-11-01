const ANTHROPIC_VERSION: &str = "2023-06-01";
const MAX_TOKENS: u32 = 32768;
const MAX_TURNS: u8 = 12;
const TIMEOUT_SECONDS: u64 = 600;
pub mod command;
pub use self::command::command;
