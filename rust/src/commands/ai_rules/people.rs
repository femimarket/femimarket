use super::*;
pub(super) fn people(
    edit_room: bool,
    rules: Option<&str>,
    facts: &mut Written,
) -> Result<(), &'static str> {
    match (edit_room, rules) {
        (true, Some(text)) => {
            let mut parsed = Rules::new(text.as_bytes());
            read(text.as_bytes(), &mut parsed).map_err(|_| "the rules file does not parse")?;
            facts.write_str("The care workers:").map_err(|_| OVERFLOW)?;
            for index in 0..parsed.staff_count {
                let (start, end) = parsed.staffs[index].name;
                write!(
                    facts,
                    "{}{}",
                    match index {
                        0 => " ",
                        _ => ", ",
                    },
                    std::str::from_utf8(&text.as_bytes()[start..end])
                        .map_err(|_| "a name is not UTF-8")?
                )
                .map_err(|_| OVERFLOW)?;
            }
            facts
                .write_str(".\nThe service users:")
                .map_err(|_| OVERFLOW)?;
            for index in 0..parsed.user_count {
                let (start, end) = parsed.users[index].name;
                write!(
                    facts,
                    "{}{}",
                    match index {
                        0 => " ",
                        _ => ", ",
                    },
                    std::str::from_utf8(&text.as_bytes()[start..end])
                        .map_err(|_| "a name is not UTF-8")?
                )
                .map_err(|_| OVERFLOW)?;
            }
            facts
                .write_str(
                    ".\nIn a rota, a care worker's section lists their calls as time, service user, part; a service user's section lists time, part, care workers.\n",
                )
                .map_err(|_| OVERFLOW)
        }
        _ => Ok(()),
    }
}
