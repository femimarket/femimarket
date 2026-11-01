use super::*;
pub(super) fn clock(out: &mut impl Write, mins: i64) -> std::fmt::Result {
    let of_day = mins.rem_euclid(24 * 60);
    write!(out, "{:02}:{:02}", of_day / 60, of_day % 60)?;
    match mins >= 24 * 60 {
        true => out.write_str("+1"),
        false => Ok(()),
    }
}
