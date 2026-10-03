const ANTHROPIC_VERSION: &str = "2023-06-01";
const MAX_TOKENS: u32 = 8192;
const MAX_TURNS: u8 = 8;
const TIMEOUT_SECONDS: u64 = 120;
pub mod command;
pub use self::command::command;
