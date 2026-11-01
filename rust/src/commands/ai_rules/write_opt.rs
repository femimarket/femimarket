use super::*;
pub(super) fn write_opt(out: &mut impl Write, value: Option<u32>) -> std::fmt::Result {
    match value {
        Some(value) => write!(out, "{}", value),
        None => out.write_str("<>"),
    }
}
