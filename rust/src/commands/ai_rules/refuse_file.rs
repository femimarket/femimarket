use super::*;
pub(super) fn refuse_file(head: &'static str, a: Show, tail: &'static str) -> Refused {
    Refused {
        place: WHERE_FILE,
        line: 0,
        column: 0,
        head,
        a,
        middle: tail,
        b: Show::Nothing,
        tail: "",
    }
}
