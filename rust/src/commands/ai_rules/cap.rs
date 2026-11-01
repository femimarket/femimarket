use super::*;
pub(super) fn cap(
    edit_room: bool,
    manager_chars: usize,
    rota_edit_chars: usize,
    said: &mut Written,
) -> Result<bool, &'static str> {
    match edit_room && manager_chars > rota_edit_chars {
        true => {
            write!(
                said,
                "A change is one short message of up to {} characters; this one is {}. Say which call goes to whom, like 'Randall M tea: Suruchi Gurung'.",
                rota_edit_chars, manager_chars
            )
                .map_err(|_| OVERFLOW)?;
            Ok(true)
        }
        false => Ok(false),
    }
}
