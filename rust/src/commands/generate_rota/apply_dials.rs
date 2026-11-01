use super::*;
pub fn apply_dials(
    rules_bytes: &[u8],
    records: Option<&[u8]>,
    strictness: u8,
    favor: u8,
    lawless: u8,
    out: &mut Written,
) -> Result<(), &'static str> {
    let text = std::str::from_utf8(rules_bytes).map_err(|_| "the rules file is not utf-8")?;
    let factor = ((f64::from(strictness) - 50.0) / 25.0).exp2();
    let lawful = 100 - lawless;
    let mut parsed = Rules::new(rules_bytes);
    read(rules_bytes, &mut parsed).map_err(|_| "the rules file the engine wrote does not parse")?;
    let mut counts = [[0u32; 3]; MAX_STAFF];
    if favor != 0 {
        let records = records.ok_or("favor needs the clock records text")?;
        let bad =
            check_history(&parsed, records, 0, &mut counts, &mut Discard).map_err(|_| OVERFLOW)?;
        if bad != 0 {
            return Err("the clock records hold lines that are not records");
        }
    }
    let mut in_rules = false;
    let mut in_staff = false;
    let mut rules_seen = false;
    for line in text.lines() {
        let trimmed = line.trim();
        if in_rules {
            if trimmed == "}" {
                in_rules = false;
                writeln!(out, "{}", line).map_err(|_| OVERFLOW)?;
                continue;
            }
            if let Some(count) = trimmed.strip_prefix("ideal start ") {
                writeln!(
                    out,
                    "ideal start {}",
                    scaled(count, factor).ok_or("ideal start is not a number")?
                )
                .map_err(|_| OVERFLOW)?;
                continue;
            }
            if let Some(count) = trimmed.strip_prefix("start ") {
                writeln!(
                    out,
                    "start {}",
                    scaled(count, factor).ok_or("start is not a number")?
                )
                .map_err(|_| OVERFLOW)?;
                continue;
            }
            if let Some(count) = trimmed.strip_prefix("lateness ") {
                writeln!(
                    out,
                    "lateness {}",
                    scaled(count, factor).ok_or("lateness is not a number")?
                )
                .map_err(|_| OVERFLOW)?;
                continue;
            }
            if let Some(count) = trimmed.strip_prefix("leaving early ") {
                writeln!(
                    out,
                    "leaving early {}",
                    scaled(count, factor * f64::from(lawful) / 100.0)
                        .ok_or("leaving early is not a number")?
                )
                .map_err(|_| OVERFLOW)?;
                continue;
            }
            if let Some(length) = trimmed.strip_prefix("night rest ") {
                let hours = hours_kept(
                    minutes_of(length).ok_or("night rest is not a length")?,
                    lawful,
                );
                if hours != 0 {
                    writeln!(out, "night rest {}h", hours).map_err(|_| OVERFLOW)?;
                }
                continue;
            }
            if let Some(lengths) = trimmed.strip_prefix("longest stretch ") {
                let (first, second) = lengths
                    .split_once(" without ")
                    .ok_or("longest stretch is not two lengths")?;
                let first_minutes = minutes_of(first).ok_or("longest stretch is not a length")?;
                let second_hours = hours_kept(
                    minutes_of(second).ok_or("longest stretch's rest is not a length")?,
                    lawful,
                );
                let first_hours = ((f64::from(first_minutes)
                    + f64::from(DAY_MINUTES - first_minutes.min(DAY_MINUTES)) * f64::from(lawless)
                        / 100.0)
                    / 60.0)
                    .round() as u32;
                if lawless != 100 && second_hours != 0 && first_hours < 24 {
                    writeln!(
                        out,
                        "longest stretch {}h without {}h",
                        first_hours, second_hours
                    )
                    .map_err(|_| OVERFLOW)?;
                }
                continue;
            }
            if trimmed == "break" && lawless >= BREAK_FROM {
                continue;
            }
            writeln!(out, "{}", line).map_err(|_| OVERFLOW)?;
            continue;
        }
        if trimmed == "rules {" {
            in_rules = true;
            rules_seen = true;
            writeln!(out, "{}", line).map_err(|_| OVERFLOW)?;
            continue;
        }
        if trimmed.starts_with("care_worker ") {
            in_staff = true;
            writeln!(out, "{}", line).map_err(|_| OVERFLOW)?;
            if favor != 0 {
                let (open, close) = match (trimmed.find('"'), trimmed.rfind('"')) {
                    (Some(open), Some(close)) if close > open => (open, close),
                    _ => return Err("a care_worker line has no quoted name"),
                };
                let name = &trimmed[open + 1..close];
                for index in 0..parsed.staff_count {
                    if text_of(rules_bytes, parsed.staffs[index].name) != name {
                        continue;
                    }
                    let [calls, _, on_time] = counts[index];
                    if calls == 0 {
                        continue;
                    }
                    let avoid = (f64::from(favor) * f64::from(calls - on_time) / f64::from(calls))
                        .round() as u32;
                    if avoid != 0 {
                        writeln!(out, "avoid minutes {}", avoid).map_err(|_| OVERFLOW)?;
                    }
                }
            }
            continue;
        }
        if in_staff && favor != 0 && trimmed.starts_with("avoid minutes ") {
            continue;
        }
        if in_staff && lawless >= BREAK_FROM && trimmed.starts_with("break ") {
            continue;
        }
        if in_staff && trimmed == "}" {
            in_staff = false;
        }
        writeln!(out, "{}", line).map_err(|_| OVERFLOW)?;
    }
    match rules_seen {
        true => Ok(()),
        false => Err("the rules file has no rules block"),
    }
}
