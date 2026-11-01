use super::*;
pub(super) fn length(out: &mut impl Write, minutes: u32) -> std::fmt::Result {
    match (minutes / 60, minutes % 60) {
        (0, m) => write!(out, "{}m", m),
        (h, 0) => write!(out, "{}h", h),
        (h, m) => write!(out, "{}h{}m", h, m),
    }
}
