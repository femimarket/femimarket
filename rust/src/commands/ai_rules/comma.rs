use super::*;
pub(super) fn comma(out: &mut impl Write, first: &mut bool) -> std::fmt::Result {
    match *first {
        true => {
            *first = false;
            Ok(())
        }
        false => out.write_str(", "),
    }
}
