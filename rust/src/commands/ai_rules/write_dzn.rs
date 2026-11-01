use super::*;
pub(super) fn write_dzn<'a>(
    rules: &Rules<'a>,
    today: &Day,
    day: u8,
    journeys: &Journeys,
    out: &mut impl Write,
) -> Result<Result<(), Refused>, std::fmt::Error> {
    let text = rules.text;
    let places = today.staff_count + today.user_count;
    let line_of = |call: usize| -> Line {
        match today.calls[call].1 {
            BLOCK_LINE => {
                let mut block = EMPTY_LINE;
                block.user = today.calls[call].0;
                block.carers = 1;
                block.latest = 24 * 60 - 1;
                block
            }
            index => rules.lines[usize::from(index)],
        }
    };
    let is_block = |call: usize| today.calls[call].1 == BLOCK_LINE;
    writeln!(out, "n_staff = {};", today.staff_count)?;
    writeln!(out, "n_users = {};", today.user_count)?;
    writeln!(out, "n_calls = {};", today.call_count)?;
    macro_rules! flat {
        ($name:expr, $count:expr, $index:ident, $each:expr) => {{
            write!(out, "{} = [", $name)?;
            let mut first = true;
            for $index in 0..$count {
                comma(out, &mut first)?;
                $each?;
            }
            writeln!(out, "];")?;
        }};
    }
    flat!(
        "call_user",
        today.call_count,
        c,
        write!(out, "{}", today.calls[c].0 + 1)
    );
    flat!(
        "call_part",
        today.call_count,
        c,
        write_opt(
            out,
            match is_block(c) {
                true => None,
                false => Some(u32::from(line_of(c).part) + 1),
            }
        )
    );
    flat!(
        "call_earliest",
        today.call_count,
        c,
        write!(out, "{}", line_of(c).earliest)
    );
    flat!(
        "call_latest",
        today.call_count,
        c,
        write!(out, "{}", line_of(c).latest)
    );
    flat!(
        "call_length",
        today.call_count,
        c,
        write!(out, "{}", line_of(c).length)
    );
    flat!(
        "call_carers",
        today.call_count,
        c,
        write!(out, "{}", line_of(c).carers)
    );
    flat!(
        "call_ideal",
        today.call_count,
        c,
        write_opt(out, line_of(c).ideal)
    );
    flat!(
        "call_from",
        today.call_count,
        c,
        write_opt(out, line_of(c).from)
    );
    flat!(
        "call_to",
        today.call_count,
        c,
        write_opt(out, line_of(c).to)
    );
    flat!(
        "call_weight",
        today.call_count,
        c,
        write!(out, "{}", line_of(c).weight)
    );
    flat!(
        "call_late",
        today.call_count,
        c,
        write!(out, "{}", line_of(c).late)
    );
    flat!(
        "call_early",
        today.call_count,
        c,
        write!(out, "{}", line_of(c).early)
    );
    flat!(
        "call_early_carers",
        today.call_count,
        c,
        write!(out, "{}", line_of(c).early_carers)
    );
    flat!(
        "call_gender",
        today.call_count,
        c,
        write_opt(out, line_of(c).gender.map(|gender| u32::from(gender) + 1))
    );
    flat!(
        "call_block",
        today.call_count,
        c,
        write!(out, "{}", is_block(c))
    );
    let mut fixed_start: [Option<u32>; MAX_CALLS] = [None; MAX_CALLS];
    let mut fixed_to: [u64; MAX_CALLS] = [0; MAX_CALLS];
    let mut night_place: [Option<u32>; MAX_STAFF] = [None; MAX_STAFF];
    let mut night_end: [Option<i32>; MAX_STAFF] = [None; MAX_STAFF];
    let mut night_length: [Option<u32>; MAX_STAFF] = [None; MAX_STAFF];
    for position in 0..today.staff_count {
        let staff = rules.staffs[usize::from(today.staffs[position])];
        for fixed in rules.fixed[usize::from(staff.first_fixed)
            ..usize::from(staff.first_fixed) + usize::from(staff.fixed_count)]
            .iter()
        {
            let user_index = match (0..rules.user_count)
                .find(|&u| rules.same(rules.users[u].name, fixed.user))
            {
                Some(user_index) => user_index,
                None => {
                    return Ok(Err(refuse_bare(
                        "no call for a fixed line: ",
                        Show::Raw(fixed.user.0, fixed.user.1),
                        " ",
                        Show::Day(fixed.day),
                        PART_TAILS[usize::from(fixed.part)],
                    )));
                }
            };
            let user = rules.users[user_index];
            let mut found_line: Option<u16> = None;
            let mut found_count = 0;
            for offset in 0..usize::from(user.line_count) {
                let line_index = usize::from(user.first_line) + offset;
                let line = rules.lines[line_index];
                if line.days & (1 << fixed.day) != 0 && line.part == fixed.part {
                    found_line = Some(line_index as u16);
                    found_count += 1;
                }
            }
            let line_index = match (found_count, found_line) {
                (1, Some(line_index)) => line_index,
                _ => {
                    return Ok(Err(refuse_bare(
                        "no call for a fixed line: ",
                        Show::Raw(fixed.user.0, fixed.user.1),
                        " ",
                        Show::Day(fixed.day),
                        PART_TAILS[usize::from(fixed.part)],
                    )));
                }
            };
            if fixed.day == day {
                if let Some(call) = (0..today.call_count).find(|&c| today.calls[c].1 == line_index)
                {
                    fixed_start[call] = Some(fixed.start);
                    fixed_to[call] |= 1 << position;
                }
            }
            if fixed.day == (day + 6) % 7 && fixed.part == 4 {
                match today_place(rules, today, &text[user.name.0..user.name.1]) {
                    Some(place) => night_place[position] = Some(place as u32 + 1),
                    None => {
                        return Ok(Err(refuse_bare(
                            "last night's service user has no call today: ",
                            Show::Raw(user.name.0, user.name.1),
                            "",
                            Show::Nothing,
                            "",
                        )));
                    }
                }
                let length = rules.lines[usize::from(line_index)].length;
                night_end[position] = Some(fixed.start as i32 + length as i32 - 24 * 60);
                night_length[position] = Some(length);
            }
        }
    }
    flat!(
        "call_fixed_start",
        today.call_count,
        c,
        write_opt(out, fixed_start[c])
    );
    write!(
        out,
        "fixed_to = array2d(1..{}, 1..{}, [",
        today.call_count, today.staff_count
    )?;
    let mut first = true;
    for c in 0..today.call_count {
        for t in 0..today.staff_count {
            comma(out, &mut first)?;
            write!(out, "{}", fixed_to[c] & (1 << t) != 0)?;
        }
    }
    writeln!(out, "]);")?;
    write!(
        out,
        "permitted_user = array2d(1..{}, 1..{}, [",
        today.user_count, today.staff_count
    )?;
    let mut first = true;
    for u in 0..today.user_count {
        for t in 0..today.staff_count {
            comma(out, &mut first)?;
            write!(
                out,
                "{}",
                rules.user_permits(
                    &rules.users[usize::from(today.users[u])],
                    &rules.staffs[usize::from(today.staffs[t])]
                )
            )?;
        }
    }
    writeln!(out, "]);")?;
    write!(
        out,
        "permitted_call = array2d(1..{}, 1..{}, [",
        today.call_count, today.staff_count
    )?;
    let mut first = true;
    for c in 0..today.call_count {
        let line = line_of(c);
        for t in 0..today.staff_count {
            comma(out, &mut first)?;
            write!(
                out,
                "{}",
                !is_block(c)
                    && rules.call_permits(&line, &rules.staffs[usize::from(today.staffs[t])])
            )?;
        }
    }
    writeln!(out, "]);")?;
    flat!(
        "staff_gender",
        today.staff_count,
        t,
        write!(
            out,
            "{}",
            u32::from(rules.staffs[usize::from(today.staffs[t])].gender) + 1
        )
    );
    flat!(
        "staff_transport",
        today.staff_count,
        t,
        write!(
            out,
            "{}",
            u32::from(rules.staffs[usize::from(today.staffs[t])].transport) + 1
        )
    );
    flat!(
        "staff_avoid_minutes",
        today.staff_count,
        t,
        write!(
            out,
            "{}",
            rules.staffs[usize::from(today.staffs[t])].avoid_minutes
        )
    );
    flat!(
        "staff_avoid_travel",
        today.staff_count,
        t,
        write!(
            out,
            "{}",
            rules.staffs[usize::from(today.staffs[t])].avoid_travel
        )
    );
    flat!(
        "staff_travel_at_most",
        today.staff_count,
        t,
        write!(
            out,
            "{}",
            match rules.staffs[usize::from(today.staffs[t])].travel_at_most {
                0 => 0,
                bound => match (0..today.staff_count)
                    .find(|&u| usize::from(today.staffs[u]) + 1 == usize::from(bound))
                {
                    Some(u) => u + 1,
                    None => 0,
                },
            }
        )
    );
    flat!(
        "staff_break",
        today.staff_count,
        t,
        write_opt(
            out,
            rules.staffs[usize::from(today.staffs[t])]
                .rest
                .map(|rest| rest.0)
        )
    );
    flat!(
        "staff_stretch",
        today.staff_count,
        t,
        write_opt(
            out,
            rules.staffs[usize::from(today.staffs[t])]
                .rest
                .map(|rest| rest.1)
        )
    );
    write!(
        out,
        "staff_part = array2d(1..{}, 1..5, [",
        today.staff_count
    )?;
    let mut first = true;
    for t in 0..today.staff_count {
        let works = rules.staffs[usize::from(today.staffs[t])].works[usize::from(day)];
        for part in 0..5 {
            comma(out, &mut first)?;
            write!(out, "{}", works & (1 << part) != 0)?;
        }
    }
    writeln!(out, "]);")?;
    write!(
        out,
        "works_with = array2d(1..{}, 1..{}, [",
        today.staff_count, today.staff_count
    )?;
    let mut first = true;
    for t in 0..today.staff_count {
        for o in 0..today.staff_count {
            comma(out, &mut first)?;
            write!(
                out,
                "{}",
                rules.works_with(
                    &rules.staffs[usize::from(today.staffs[t])],
                    &rules.staffs[usize::from(today.staffs[o])]
                )
            )?;
        }
    }
    writeln!(out, "]);")?;
    flat!(
        "night_place",
        today.staff_count,
        t,
        write_opt(out, night_place[t])
    );
    flat!(
        "night_end",
        today.staff_count,
        t,
        match night_end[t] {
            Some(value) => write!(out, "{}", value),
            None => out.write_str("<>"),
        }
    );
    flat!(
        "night_length",
        today.staff_count,
        t,
        write_opt(out, night_length[t])
    );
    flat!(
        "user_distinct",
        today.user_count,
        u,
        write_opt(out, rules.users[usize::from(today.users[u])].distinct)
    );
    flat!(
        "user_per_carer",
        today.user_count,
        u,
        write_opt(out, rules.users[usize::from(today.users[u])].per_carer)
    );
    flat!(
        "user_hours_from",
        today.user_count,
        u,
        write_opt(
            out,
            rules.users[usize::from(today.users[u])]
                .hours
                .map(|hours| hours.0)
        )
    );
    flat!(
        "user_hours_to",
        today.user_count,
        u,
        write_opt(
            out,
            rules.users[usize::from(today.users[u])]
                .hours
                .map(|hours| hours.1)
        )
    );
    flat!(
        "user_cover",
        today.user_count,
        u,
        write_opt(
            out,
            rules.users[usize::from(today.users[u])]
                .cover
                .map(|cover| cover.0)
        )
    );
    flat!(
        "user_last_from",
        today.user_count,
        u,
        write_opt(
            out,
            rules.users[usize::from(today.users[u])]
                .cover
                .map(|cover| cover.1)
        )
    );
    flat!(
        "user_last_to",
        today.user_count,
        u,
        write_opt(
            out,
            rules.users[usize::from(today.users[u])]
                .cover
                .map(|cover| cover.2)
        )
    );
    for (way, name) in [
        (0usize, "car_mins"),
        (1, "bike_mins"),
        (2, "walk_mins"),
        (3, "public_mins"),
    ] {
        write!(out, "{} = array2d(1..{}, 1..{}, [", name, places, places)?;
        let mut first = true;
        for here in 0..places {
            for there in 0..places {
                comma(out, &mut first)?;
                match journeys.minutes[person_of_place(rules, today, here)]
                    [person_of_place(rules, today, there)][way]
                {
                    ABSENT => out.write_str("<>")?,
                    minutes => write!(out, "{}", minutes)?,
                }
            }
        }
        writeln!(out, "]);")?;
    }
    for (rule, first_name, second_name) in RULE_NUMBERS {
        match rules.present[rule] {
            true => {
                writeln!(out, "{} = {};", first_name, rules.numbers[rule][0])?;
                if !second_name.is_empty() {
                    writeln!(out, "{} = {};", second_name, rules.numbers[rule][1])?;
                }
            }
            false => {
                writeln!(out, "{} = <>;", first_name)?;
                if !second_name.is_empty() {
                    writeln!(out, "{} = <>;", second_name)?;
                }
            }
        }
    }
    for (rule, flag) in FLAGS {
        writeln!(out, "{} = {};", flag, rules.present[rule])?;
    }
    Ok(Ok(()))
}
