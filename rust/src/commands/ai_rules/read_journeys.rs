use super::*;
pub fn read_journeys<'a>(rules: &Rules<'a>, text: &[u8], journeys: &mut Journeys) {
    *journeys = Journeys::new();
    for line in text.split(|&b| b == b'\n') {
        let trimmed = trim_spaces(line);
        if is_blank(trimmed) {
            continue;
        }
        let colon = match trimmed.iter().position(|&b| b == b':') {
            Some(colon) => colon,
            None => continue,
        };
        let key = &trimmed[..colon];
        let value = match trimmed[colon + 1..].iter().position(|&b| b != b' ') {
            Some(start) => &trimmed[colon + 1 + start..],
            None => continue,
        };
        let to = match key.windows(4).position(|window| window == b" to ") {
            Some(to) => to,
            None => continue,
        };
        let (here, there) = match (
            person_index(rules, trim_spaces(&key[..to])),
            person_index(rules, trim_spaces(&key[to + 4..])),
        ) {
            (Some(here), Some(there)) => (here, there),
            _ => continue,
        };
        if value == b"none" {
            continue;
        }
        for field in value.split(|&b| b == b',') {
            let field = match field.iter().position(|&b| b != b' ') {
                Some(start) => &field[start..],
                None => continue,
            };
            let mut words = field.split(|&b| b == b' ').filter(|word| !word.is_empty());
            let first = match words.next() {
                Some(first) => first,
                None => continue,
            };
            let way = match first {
                b"public" => {
                    words.next();
                    3
                }
                b"car" => 0,
                b"bike" => 1,
                b"walk" => 2,
                _ => continue,
            };
            let count = match words.next() {
                Some(count) => count,
                None => continue,
            };
            let mut minutes = 0u32;
            for &b in count {
                if b.is_ascii_digit() {
                    minutes = minutes
                        .saturating_mul(10)
                        .saturating_add(u32::from(b - b'0'));
                }
            }
            journeys.minutes[here][there][way] = minutes.min(u32::from(ABSENT - 1)) as u16;
        }
    }
}
