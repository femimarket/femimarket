use super::*;
pub(super) fn refuse_at(
    line: u32,
    column: u32,
    head: &'static str,
    a: Show,
    middle: &'static str,
    b: Show,
) -> Refused {
    Refused {
        place: WHERE_LINE,
        line,
        column,
        head,
        a,
        middle,
        b,
        tail: "",
    }
}
