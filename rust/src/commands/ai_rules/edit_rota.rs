use super::*;
pub fn edit_rota(
    rules_bytes: &[u8],
    travel_bytes: &[u8],
    rota: &str,
    changes: &str,
    confirmed: bool,
    out: &mut Written,
    said: &mut Written,
) -> Result<bool, &'static str> {
    let mut rules = Rules::new(rules_bytes);
    match read(rules_bytes, &mut rules) {
        Ok(()) => {}
        Err(refused) => {
            said.write_str("the rules file does not parse: ")
                .map_err(|_| OVERFLOW)?;
            write_refusal("rules", rules_bytes, &refused, said).map_err(|_| OVERFLOW)?;
            return Ok(false);
        }
    }
    let mut journeys = Journeys::new();
    read_journeys(&rules, travel_bytes, &mut journeys);
    let mut rota_lines = rota.lines();
    let day = match rota_lines
        .next()
        .and_then(|first| first.split(": ").next())
        .and_then(|head| head.rsplit(", ").next())
        .and_then(|name| DAYS.iter().position(|day| *day == name))
    {
        Some(day) => day as u8,
        None => {
            said.write_str("the rota's first line names no day")
                .map_err(|_| OVERFLOW)?;
            return Ok(false);
        }
    };
    let day_name = DAYS[usize::from(day)];
    let part_name = |part: u8| match part < 5 {
        true => PARTS[usize::from(part)],
        false => "block",
    };
    let mut seats = [EMPTY_SEAT; MAX_CALLS];
    let mut seat_count = 0usize;
    let mut user: Option<usize> = None;
    for line in rota_lines {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if !line.starts_with("  ") {
            if !trimmed.ends_with(':') {
                continue;
            }
            let name = &trimmed[..trimmed.len() - 1];
            user = match person_index(&rules, name.as_bytes()) {
                Some(index) if index < rules.staff_count => None,
                Some(index) => Some(index - rules.staff_count),
                None => {
                    write!(
                        said,
                        "the rota names {}, who is not in the rules file",
                        name
                    )
                    .map_err(|_| OVERFLOW)?;
                    return Ok(false);
                }
            };
            continue;
        }
        let u = match user {
            Some(u) => u,
            None => continue,
        };
        let mut fields = trimmed.split("  ");
        let (range, part_word, carers_word) = match (fields.next(), fields.next(), fields.next()) {
            (Some(range), Some(part_word), Some(carers_word)) => (range, part_word, carers_word),
            _ => {
                write!(said, "a line of the rota cannot be read: {}", trimmed)
                    .map_err(|_| OVERFLOW)?;
                return Ok(false);
            }
        };
        let mut ends = range.split('-');
        let (start, end) = match (
            ends.next().and_then(clock_value),
            ends.next().and_then(clock_value),
        ) {
            (Some(start), Some(end)) => (start, end),
            _ => {
                write!(said, "a time of the rota cannot be read: {}", range)
                    .map_err(|_| OVERFLOW)?;
                return Ok(false);
            }
        };
        if seat_count == MAX_CALLS {
            return Err("the rota holds more calls than the engine keeps room for");
        }
        let mut seat = EMPTY_SEAT;
        seat.user = u as u16;
        seat.part = match PARTS.iter().position(|part| *part == part_word) {
            Some(part) => part as u8,
            None => 5,
        };
        seat.line = match seat.part < 5 {
            true => line_of_part(&rules, u, day, seat.part),
            false => BLOCK_LINE,
        };
        seat.start = start;
        seat.end = end;
        if carers_word != "NOBODY" {
            for carer in carers_word.split(", ") {
                match person_index(&rules, carer.as_bytes()) {
                    Some(index)
                        if index < rules.staff_count && usize::from(seat.carer_count) < 4 =>
                    {
                        seat.carers[usize::from(seat.carer_count)] = index as u16;
                        seat.carer_count += 1;
                    }
                    _ => {
                        write!(
                            said,
                            "the rota names {}, who is not a care worker of the rules file",
                            carer
                        )
                        .map_err(|_| OVERFLOW)?;
                        return Ok(false);
                    }
                }
            }
        }
        seats[seat_count] = seat;
        seat_count += 1;
    }
    let mut any = false;
    for change in changes.lines() {
        let change = change.trim();
        if change.is_empty() {
            continue;
        }
        let (left, right) = match change.split_once(": ") {
            Some(pair) => pair,
            None => {
                write!(
                    said,
                    "a change is written '<service user> <part>: <carer>, <carer>', not: {}",
                    change
                )
                .map_err(|_| OVERFLOW)?;
                return Ok(false);
            }
        };
        let (user_name, part_word) = match left.rsplit_once(' ') {
            Some(pair) => pair,
            None => {
                write!(
                    said,
                    "a change names the service user and the part of the day before the colon, not: {}",
                    change
                )
                    .map_err(|_| OVERFLOW)?;
                return Ok(false);
            }
        };
        let part = match PARTS.iter().position(|part| *part == part_word) {
            Some(part) => part as u8,
            None => {
                write!(
                    said,
                    "{} is not a part of the day (morning, lunch, tea, evening, night): {}",
                    part_word, change
                )
                .map_err(|_| OVERFLOW)?;
                return Ok(false);
            }
        };
        let index = match (0..seat_count).find(|&s| {
            seats[s].part == part
                && text_of(rules.text, rules.users[usize::from(seats[s].user)].name) == user_name
        }) {
            Some(index) => index,
            None => {
                write!(
                    said,
                    "the rota has no {} call of {} on {}",
                    part_word, user_name, day_name
                )
                .map_err(|_| OVERFLOW)?;
                return Ok(false);
            }
        };
        let mut seat = seats[index];
        let mut named = false;
        let mut carers = [0u16; 4];
        let mut carer_count = 0u8;
        for field in right.split(", ") {
            match field.strip_prefix("starts ") {
                Some(word) => match clock_value(word) {
                    Some(start) => {
                        seat.end = start + (seat.end - seat.start);
                        seat.start = start;
                    }
                    None => {
                        write!(said, "starts needs hh:mm, not: {}", field).map_err(|_| OVERFLOW)?;
                        return Ok(false);
                    }
                },
                None => {
                    named = true;
                    if field == "nobody" {
                        continue;
                    }
                    match person_index(&rules, field.as_bytes()) {
                        Some(carer)
                            if carer < rules.staff_count && usize::from(carer_count) < 4 =>
                        {
                            carers[usize::from(carer_count)] = carer as u16;
                            carer_count += 1;
                        }
                        _ => {
                            write!(said, "no care worker named {} in the rules file", field)
                                .map_err(|_| OVERFLOW)?;
                            return Ok(false);
                        }
                    }
                }
            }
        }
        if named {
            seat.carers = carers;
            seat.carer_count = carer_count;
        }
        seat.changed = true;
        seats[index] = seat;
        any = true;
    }
    if !any {
        said.write_str(
            "no change was given: one line per change, '<service user> <part>: <carer>, <carer>'",
        )
        .map_err(|_| OVERFLOW)?;
        return Ok(false);
    }
    let user_name = |seat: &Seat| text_of(rules.text, rules.users[usize::from(seat.user)].name);
    let staff_name = |t: u16| text_of(rules.text, rules.staffs[usize::from(t)].name);
    let said_from = said.len;
    let mut touched = [false; MAX_STAFF];
    for s in 0..seat_count {
        let seat = seats[s];
        if !seat.changed {
            continue;
        }
        for &t in &seat.carers[..usize::from(seat.carer_count)] {
            touched[usize::from(t)] = true;
        }
        if seat.line == BLOCK_LINE {
            continue;
        }
        let line = rules.lines[usize::from(seat.line)];
        let found = rules.users[usize::from(seat.user)];
        if u32::from(seat.carer_count) < line.carers {
            write!(
                said,
                "{}'s {} call at ",
                user_name(&seat),
                part_name(seat.part)
            )
            .map_err(|_| OVERFLOW)?;
            clock(said, i64::from(seat.start)).map_err(|_| OVERFLOW)?;
            writeln!(
                said,
                " has {} of the {} carers it needs",
                seat.carer_count, line.carers
            )
            .map_err(|_| OVERFLOW)?;
        }
        let low = match line.from {
            Some(from) => from,
            None => line.earliest,
        };
        let high = match line.to {
            Some(to) => to,
            None => line.latest,
        };
        if seat.start < low || seat.start > high {
            write!(
                said,
                "{}'s {} call starts at ",
                user_name(&seat),
                part_name(seat.part)
            )
            .map_err(|_| OVERFLOW)?;
            clock(said, i64::from(seat.start)).map_err(|_| OVERFLOW)?;
            said.write_str("; the rules allow ").map_err(|_| OVERFLOW)?;
            clock(said, i64::from(low)).map_err(|_| OVERFLOW)?;
            said.write_str(" to ").map_err(|_| OVERFLOW)?;
            clock(said, i64::from(high)).map_err(|_| OVERFLOW)?;
            writeln!(said).map_err(|_| OVERFLOW)?;
        }
        for (position, &t) in seat.carers[..usize::from(seat.carer_count)]
            .iter()
            .enumerate()
        {
            let staff = rules.staffs[usize::from(t)];
            if !(rules.call_permits(&line, &staff) || rules.user_permits(&found, &staff)) {
                writeln!(
                    said,
                    "{} is not permitted at {}",
                    staff_name(t),
                    user_name(&seat)
                )
                .map_err(|_| OVERFLOW)?;
            }
            if staff.works[usize::from(day)] == 0 {
                writeln!(said, "{} does not work on {}", staff_name(t), day_name)
                    .map_err(|_| OVERFLOW)?;
            } else if staff.works[usize::from(day)] & (1 << seat.part) == 0 {
                writeln!(
                    said,
                    "{} does not work the {} on {}",
                    staff_name(t),
                    part_name(seat.part),
                    day_name
                )
                .map_err(|_| OVERFLOW)?;
            }
            match line.gender {
                Some(gender) if gender != staff.gender => writeln!(
                    said,
                    "{}'s {} call asks for a {} carer, which {} is not",
                    user_name(&seat),
                    part_name(seat.part),
                    GENDERS[usize::from(gender)],
                    staff_name(t)
                )
                .map_err(|_| OVERFLOW)?,
                _ => {}
            }
            if rules.present[RULE_PAIRS] {
                for &other in &seat.carers[position + 1..usize::from(seat.carer_count)] {
                    if !rules.works_with(
                        &rules.staffs[usize::from(t)],
                        &rules.staffs[usize::from(other)],
                    ) {
                        writeln!(
                            said,
                            "{} and {} may not work together",
                            staff_name(t),
                            staff_name(other)
                        )
                        .map_err(|_| OVERFLOW)?;
                    }
                }
            }
        }
    }
    for t in 0..rules.staff_count {
        if !touched[t] {
            continue;
        }
        let staff = rules.staffs[t];
        let mut mine = [0u16; MAX_CALLS];
        let mut count = 0usize;
        for s in 0..seat_count {
            if seats[s].carers[..usize::from(seats[s].carer_count)].contains(&(t as u16)) {
                mine[count] = s as u16;
                count += 1;
            }
        }
        mine[..count].sort_unstable_by_key(|&s| seats[usize::from(s)].start);
        let mut previous: Option<Seat> = None;
        let mut window = 0u32;
        let mut said_break = false;
        for &s in &mine[..count] {
            let seat = seats[usize::from(s)];
            match previous {
                None => window = seat.start,
                Some(before) => {
                    if seat.start < before.end {
                        write!(
                            said,
                            "{} would be at {} until ",
                            staff_name(t as u16),
                            user_name(&before)
                        )
                        .map_err(|_| OVERFLOW)?;
                        clock(said, i64::from(before.end)).map_err(|_| OVERFLOW)?;
                        write!(said, " and at {} from ", user_name(&seat)).map_err(|_| OVERFLOW)?;
                        clock(said, i64::from(seat.start)).map_err(|_| OVERFLOW)?;
                        writeln!(said).map_err(|_| OVERFLOW)?;
                    } else {
                        let arrival = before.end
                            + journey(
                                &journeys,
                                staff.transport,
                                rules.staff_count + usize::from(before.user),
                                rules.staff_count + usize::from(seat.user),
                            );
                        let allowed = match seat.line {
                            BLOCK_LINE => 0,
                            line => rules.lines[usize::from(line)].late,
                        };
                        if arrival > seat.start + allowed {
                            write!(
                                said,
                                "{} would reach {} at ",
                                staff_name(t as u16),
                                user_name(&seat)
                            )
                            .map_err(|_| OVERFLOW)?;
                            clock(said, i64::from(arrival)).map_err(|_| OVERFLOW)?;
                            said.write_str(" for the ").map_err(|_| OVERFLOW)?;
                            clock(said, i64::from(seat.start)).map_err(|_| OVERFLOW)?;
                            writeln!(
                                said,
                                " {} call, {} minutes late; the call allows {}",
                                part_name(seat.part),
                                arrival - seat.start,
                                allowed
                            )
                            .map_err(|_| OVERFLOW)?;
                        }
                    }
                    match staff.rest {
                        Some((rest, stretch)) if rules.present[RULE_BREAK] => {
                            if seat.start >= before.end + rest {
                                window = seat.start;
                            } else if seat.end > window + stretch && !said_break {
                                write!(said, "{} would work from ", staff_name(t as u16))
                                    .map_err(|_| OVERFLOW)?;
                                clock(said, i64::from(window)).map_err(|_| OVERFLOW)?;
                                said.write_str(" to ").map_err(|_| OVERFLOW)?;
                                clock(said, i64::from(seat.end)).map_err(|_| OVERFLOW)?;
                                said.write_str(" without a ").map_err(|_| OVERFLOW)?;
                                length(said, rest).map_err(|_| OVERFLOW)?;
                                said.write_str(" break; the rules allow ")
                                    .map_err(|_| OVERFLOW)?;
                                length(said, stretch).map_err(|_| OVERFLOW)?;
                                writeln!(said).map_err(|_| OVERFLOW)?;
                                said_break = true;
                            }
                        }
                        _ => {}
                    }
                }
            }
            previous = Some(seat);
        }
        if rules.present[RULE_NIGHT] {
            let rest = rules.numbers[RULE_NIGHT][0] * 60;
            for &n in &mine[..count] {
                let night = seats[usize::from(n)];
                if night.part != 4 {
                    continue;
                }
                for &s in &mine[..count] {
                    let seat = seats[usize::from(s)];
                    if s == n || seat.part == 4 || seat.end + rest <= night.start {
                        continue;
                    }
                    write!(
                        said,
                        "{} would finish at {} at ",
                        staff_name(t as u16),
                        user_name(&seat)
                    )
                    .map_err(|_| OVERFLOW)?;
                    clock(said, i64::from(seat.end)).map_err(|_| OVERFLOW)?;
                    said.write_str(", ").map_err(|_| OVERFLOW)?;
                    length(said, night.start.saturating_sub(seat.end)).map_err(|_| OVERFLOW)?;
                    said.write_str(" before the night call; the rules want ")
                        .map_err(|_| OVERFLOW)?;
                    length(said, rest).map_err(|_| OVERFLOW)?;
                    writeln!(said).map_err(|_| OVERFLOW)?;
                }
            }
        }
    }
    match (said.len == said_from, confirmed) {
        (true, _) => {
            said.write_str(
                    "applied: the change keeps every rule; the rota on the rota page is the changed one, its cost not re-solved",
                )
                .map_err(|_| OVERFLOW)?
        }
        (false, true) => {
            said.write_str(
                    "applied as the manager confirmed; the rota on the rota page is the changed one, its cost not re-solved",
                )
                .map_err(|_| OVERFLOW)?
        }
        (false, false) => {
            said.write_str(
                    "nothing is changed yet: ask the manager whether to go ahead, and call edit_rota again with confirmed true when they say so",
                )
                .map_err(|_| OVERFLOW)?;
            return Ok(false);
        }
    }
    writeln!(
        out,
        "{}, {}: {}",
        text_of(rules.text, rules.provider),
        day_name,
        CHANGED_BY_HAND
    )
    .map_err(|_| OVERFLOW)?;
    let calls = (0..seat_count).filter(|&s| seats[s].part < 5).count();
    let uncovered: u32 = (0..seat_count)
        .filter(|&s| seats[s].line != BLOCK_LINE)
        .map(|s| {
            rules.lines[usize::from(seats[s].line)]
                .carers
                .saturating_sub(u32::from(seats[s].carer_count))
        })
        .sum();
    writeln!(
        out,
        "calls {}, blocks used {}, uncovered seats {}, taxis 0",
        calls,
        seat_count - calls,
        uncovered
    )
    .map_err(|_| OVERFLOW)?;
    for t in 0..rules.staff_count {
        let staff = rules.staffs[t];
        let mut mine = [0u16; MAX_CALLS];
        let mut count = 0usize;
        for s in 0..seat_count {
            if seats[s].carers[..usize::from(seats[s].carer_count)].contains(&(t as u16)) {
                mine[count] = s as u16;
                count += 1;
            }
        }
        if staff.works[usize::from(day)] == 0 && count == 0 {
            continue;
        }
        mine[..count].sort_unstable_by_key(|&s| seats[usize::from(s)].start);
        writeln!(out).map_err(|_| OVERFLOW)?;
        writeln!(out, "{}:", staff_name(t as u16)).map_err(|_| OVERFLOW)?;
        let mut previous: Option<Seat> = None;
        for &s in &mine[..count] {
            let seat = seats[usize::from(s)];
            let arrival = match previous {
                None => seat.start,
                Some(before) => (before.end
                    + journey(
                        &journeys,
                        staff.transport,
                        rules.staff_count + usize::from(before.user),
                        rules.staff_count + usize::from(seat.user),
                    ))
                .max(seat.start),
            };
            out.write_str("  ").map_err(|_| OVERFLOW)?;
            clock(out, i64::from(arrival)).map_err(|_| OVERFLOW)?;
            out.write_str("-").map_err(|_| OVERFLOW)?;
            clock(out, i64::from(seat.end)).map_err(|_| OVERFLOW)?;
            write!(out, "  {}  {}", user_name(&seat), part_name(seat.part))
                .map_err(|_| OVERFLOW)?;
            if arrival > seat.start {
                write!(out, "  late {}m", arrival - seat.start).map_err(|_| OVERFLOW)?;
            }
            writeln!(out).map_err(|_| OVERFLOW)?;
            previous = Some(seat);
        }
    }
    writeln!(out).map_err(|_| OVERFLOW)?;
    for u in 0..rules.user_count {
        if !(0..seat_count).any(|s| usize::from(seats[s].user) == u) {
            continue;
        }
        writeln!(out, "{}:", text_of(rules.text, rules.users[u].name)).map_err(|_| OVERFLOW)?;
        for s in 0..seat_count {
            let seat = seats[s];
            if usize::from(seat.user) != u {
                continue;
            }
            out.write_str("  ").map_err(|_| OVERFLOW)?;
            clock(out, i64::from(seat.start)).map_err(|_| OVERFLOW)?;
            out.write_str("-").map_err(|_| OVERFLOW)?;
            clock(out, i64::from(seat.end)).map_err(|_| OVERFLOW)?;
            write!(out, "  {}  ", part_name(seat.part)).map_err(|_| OVERFLOW)?;
            if seat.carer_count == 0 {
                out.write_str("NOBODY").map_err(|_| OVERFLOW)?;
            }
            for (position, &t) in seat.carers[..usize::from(seat.carer_count)]
                .iter()
                .enumerate()
            {
                write!(
                    out,
                    "{}{}",
                    match position {
                        0 => "",
                        _ => ", ",
                    },
                    staff_name(t)
                )
                .map_err(|_| OVERFLOW)?;
            }
            writeln!(out).map_err(|_| OVERFLOW)?;
        }
    }
    Ok(true)
}
