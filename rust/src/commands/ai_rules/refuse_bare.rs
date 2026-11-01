use super::*;
pub(super) fn refuse_bare(
    head: &'static str,
    a: Show,
    middle: &'static str,
    b: Show,
    tail: &'static str,
) -> Refused {
    Refused {
        place: WHERE_BARE,
        line: 0,
        column: 0,
        head,
        a,
        middle,
        b,
        tail,
    }
}
