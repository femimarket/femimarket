use super::*;
pub fn missing_journeys<'a>(
    rules: &Rules<'a>,
    day: u8,
    journeys: &Journeys,
    limit: usize,
    out: &mut impl Write,
) -> Result<usize, std::fmt::Error> {
    let today = day_of(rules, day);
    let taxi_or_lift = rules.present[RULE_TAXI] || rules.present[RULE_LIFT];
    let mut modes = [false; 4];
    if taxi_or_lift {
        modes[0] = true;
    }
    for position in 0..today.staff_count {
        match rules.staffs[usize::from(today.staffs[position])].transport {
            1 | 2 => modes[0] = true,
            3 => modes[1] = true,
            _ => modes[2] = true,
        }
    }
    let mut missing = 0usize;
    let lacks = |here: usize,
                 there: usize,
                 mode: usize,
                 out: &mut dyn Write,
                 missing: &mut usize|
     -> std::fmt::Result {
        let has = match mode {
            2 => {
                journeys.minutes[here][there][2] != ABSENT
                    || journeys.minutes[here][there][3] != ABSENT
            }
            mode => journeys.minutes[here][there][mode] != ABSENT,
        };
        if !has {
            if *missing < limit {
                writeln!(
                    out,
                    "{} to {} by {}",
                    text_of(rules.text, person_name(rules, here)),
                    text_of(rules.text, person_name(rules, there)),
                    match mode {
                        0 => "car",
                        1 => "bike",
                        _ => "public transport or on foot",
                    }
                )?;
            }
            *missing += 1;
        }
        Ok(())
    };
    for position in 0..today.staff_count {
        let staff_index = usize::from(today.staffs[position]);
        let mode = match rules.staffs[staff_index].transport {
            1 | 2 => 0,
            3 => 1,
            _ => 2,
        };
        for u in 0..today.user_count {
            let user_index = rules.staff_count + usize::from(today.users[u]);
            lacks(staff_index, user_index, mode, out, &mut missing)?;
            if taxi_or_lift && mode != 0 {
                lacks(staff_index, user_index, 0, out, &mut missing)?;
            }
        }
    }
    for a in 0..today.user_count {
        for b in 0..today.user_count {
            if a == b {
                continue;
            }
            let here = rules.staff_count + usize::from(today.users[a]);
            let there = rules.staff_count + usize::from(today.users[b]);
            for mode in 0..3 {
                if modes[mode] {
                    lacks(here, there, mode, out, &mut missing)?;
                }
            }
        }
    }
    Ok(missing)
}
