use super::*;
pub fn check_history<'a>(
    rules: &Rules<'a>,
    text: &[u8],
    limit: usize,
    counts: &mut [[u32; 3]; MAX_STAFF],
    out: &mut impl Write,
) -> Result<usize, std::fmt::Error> {
    let mut bad = 0usize;
    for (number, line) in text.split(|&b| b == b'\n').enumerate() {
        let trimmed = trim_spaces(line);
        if is_blank(trimmed) {
            continue;
        }
        let shown = match std::str::from_utf8(trimmed) {
            Ok(shown) => shown,
            Err(_) => "",
        };
        let wrong = |bad: &mut usize, out: &mut dyn Write, what: &str| -> std::fmt::Result {
            *bad += 1;
            match *bad <= limit {
                true => writeln!(out, "line {}: {}: {}", number + 1, what, shown),
                false => Ok(()),
            }
        };
        let colon = match trimmed.iter().position(|&b| b == b':') {
            Some(colon) => colon,
            None => {
                wrong(
                    &mut bad,
                    out,
                    "not \"DAY WORKER at SERVICE USER PART: arrived hh:mm\" or \"...: missed\"",
                )?;
                continue;
            }
        };
        let key = trim_spaces(&trimmed[..colon]);
        let rest = trim_spaces(&trimmed[colon + 1..]);
        let day = match DAY_WORDS.iter().position(|word| {
            key.len() > word.len()
                && &key[..word.len()] == word.as_bytes()
                && key[word.len()] == b' '
        }) {
            Some(day) => day,
            None => {
                wrong(&mut bad, out, "no day (mon..sun) at the start")?;
                continue;
            }
        };
        let after_day = trim_spaces(&key[DAY_WORDS[day].len()..]);
        let space = match after_day.iter().rposition(|&b| b == b' ') {
            Some(space) => space,
            None => {
                wrong(&mut bad, out, "no part of the day at the end")?;
                continue;
            }
        };
        let part = match PARTS
            .iter()
            .position(|part| part.as_bytes() == &after_day[space + 1..])
        {
            Some(part) => part,
            None => {
                wrong(
                    &mut bad,
                    out,
                    "no part of the day (morning lunch tea evening night) at the end",
                )?;
                continue;
            }
        };
        let names = trim_spaces(&after_day[..space]);
        let at = match names.windows(4).position(|window| window == b" at ") {
            Some(at) => at,
            None => {
                wrong(
                    &mut bad,
                    out,
                    "no \" at \" between the care worker and the service user",
                )?;
                continue;
            }
        };
        let worker = trim_spaces(&names[..at]);
        let user_name = trim_spaces(&names[at + 4..]);
        let staff = match (0..rules.staff_count)
            .find(|&index| text_of(rules.text, rules.staffs[index].name).as_bytes() == worker)
        {
            Some(staff) => staff,
            None => {
                wrong(&mut bad, out, "not a care worker of the rules")?;
                continue;
            }
        };
        let user = match (0..rules.user_count)
            .find(|&index| text_of(rules.text, rules.users[index].name).as_bytes() == user_name)
        {
            Some(user) => user,
            None => {
                wrong(&mut bad, out, "not a service user of the rules")?;
                continue;
            }
        };
        let first = usize::from(rules.users[user].first_line);
        let call = match (first..first + usize::from(rules.users[user].line_count)).find(|&index| {
            usize::from(rules.lines[index].part) == part
                && rules.lines[index].days & (1 << day) != 0
        }) {
            Some(index) => rules.lines[index],
            None => {
                wrong(
                    &mut bad,
                    out,
                    "no such call of that service user on that day",
                )?;
                continue;
            }
        };
        if rest == b"missed" {
            counts[staff][0] += 1;
            continue;
        }
        let minutes = match rest.strip_prefix(b"arrived ") {
            Some(
                [
                    h1 @ b'0'..=b'9',
                    h0 @ b'0'..=b'9',
                    b':',
                    m1 @ b'0'..=b'9',
                    m0 @ b'0'..=b'9',
                ],
            ) if (h1 - b'0') * 10 + (h0 - b'0') < 24 && (m1 - b'0') * 10 + (m0 - b'0') < 60 => {
                (u32::from(h1 - b'0') * 10 + u32::from(h0 - b'0')) * 60
                    + u32::from(m1 - b'0') * 10
                    + u32::from(m0 - b'0')
            }
            _ => {
                wrong(
                    &mut bad,
                    out,
                    "not \"arrived hh:mm\" or \"missed\" after the colon",
                )?;
                continue;
            }
        };
        counts[staff][0] += 1;
        counts[staff][1] += 1;
        if minutes <= call.latest + call.late {
            counts[staff][2] += 1;
        }
    }
    Ok(bad)
}
