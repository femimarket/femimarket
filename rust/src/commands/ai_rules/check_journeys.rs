use super::*;
pub fn check_journeys<'a>(
    rules: &Rules<'a>,
    text: &[u8],
    limit: usize,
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
        let colon = match trimmed.iter().position(|&b| b == b':') {
            Some(colon) => colon,
            None => {
                bad += 1;
                if bad <= limit {
                    writeln!(
                        out,
                        "line {}: not \"A to B: car N minutes, bike N minutes, walk N minutes, public transport N minutes\": {}",
                        number + 1,
                        shown
                    )?;
                }
                continue;
            }
        };
        let key = &trimmed[..colon];
        let to = match key.windows(4).position(|window| window == b" to ") {
            Some(to) => to,
            None => {
                bad += 1;
                if bad <= limit {
                    writeln!(
                        out,
                        "line {}: no \" to \" between two names: {}",
                        number + 1,
                        shown
                    )?;
                }
                continue;
            }
        };
        let mut wrong = false;
        for name in [trim_spaces(&key[..to]), trim_spaces(&key[to + 4..])] {
            if person_index(rules, name).is_none() {
                wrong = true;
                if bad < limit {
                    writeln!(
                        out,
                        "line {}: nobody in the rules file is called \"{}\"",
                        number + 1,
                        match std::str::from_utf8(name) {
                            Ok(name) => name,
                            Err(_) => "",
                        }
                    )?;
                }
            }
        }
        if person_index(rules, trim_spaces(&key[..to])).is_some()
            && person_index(rules, trim_spaces(&key[to + 4..])).is_some()
            && trim_spaces(&key[..to]) == trim_spaces(&key[to + 4..])
        {
            wrong = true;
            if bad < limit {
                writeln!(
                    out,
                    "line {}: a journey from a person to themselves: {}",
                    number + 1,
                    shown
                )?;
            }
        }
        let value = match trimmed[colon + 1..].iter().position(|&b| b != b' ') {
            Some(start) => &trimmed[colon + 1 + start..],
            None => b"",
        };
        if value != b"none" {
            for field in value.split(|&b| b == b',') {
                let field = match field.iter().position(|&b| b != b' ') {
                    Some(start) => &field[start..],
                    None => &field[..0],
                };
                let mut words = field.split(|&b| b == b' ').filter(|word| !word.is_empty());
                let first = words.next();
                let way_ok = match first {
                    Some(b"public") => words.next() == Some(b"transport"),
                    Some(b"car") | Some(b"bike") | Some(b"walk") => true,
                    _ => false,
                };
                let count = words.next();
                let count_ok = match count {
                    Some(count) => !count.is_empty() && count.iter().all(|b| b.is_ascii_digit()),
                    None => false,
                };
                let unit_ok = words.next() == Some(b"minutes") && words.next().is_none();
                if !(way_ok && count_ok && unit_ok) {
                    wrong = true;
                    if bad < limit {
                        writeln!(
                            out,
                            "line {}: a way is \"car N minutes\", \"bike N minutes\", \"walk N minutes\" or \"public transport N minutes\": {}",
                            number + 1,
                            shown
                        )?;
                    }
                    break;
                }
            }
        }
        if wrong {
            bad += 1;
        }
    }
    Ok(bad)
}
