use super::*;
pub fn rota_text<'a>(
    rules: &Rules<'a>,
    day: u8,
    solution: &Solution<'_>,
    out: &mut impl Write,
) -> std::fmt::Result {
    let today = day_of(rules, day);
    let is_block = |c: usize| today.calls[c].1 == BLOCK_LINE;
    let part_of = |c: usize| match is_block(c) {
        true => "block",
        false => PARTS[usize::from(rules.lines[usize::from(today.calls[c].1)].part)],
    };
    let user_name = |c: usize| {
        text_of(
            rules.text,
            rules.users[usize::from(today.users[usize::from(today.calls[c].0)])].name,
        )
    };
    let calls = (0..today.call_count).filter(|&c| !is_block(c)).count();
    let blocks_used = (0..today.call_count)
        .filter(|&c| is_block(c) && (solution.minutes)(c) > 0)
        .count();
    let uncovered: i64 = (0..today.call_count).map(|c| (solution.uncovered)(c)).sum();
    let taxis = (0..today.call_count)
        .map(|c| {
            (0..today.staff_count)
                .filter(|&t| (solution.taxi)(c, t))
                .count()
        })
        .sum::<usize>();
    writeln!(
        out,
        "{}, {}: cost {}, {}",
        text_of(rules.text, rules.provider),
        DAYS[usize::from(day)],
        solution.penalty,
        match solution.complete {
            true => "proven lowest cost",
            false => "a rota obeying every rule, not the cheapest",
        }
    )?;
    writeln!(
        out,
        "calls {}, blocks used {}, uncovered seats {}, taxis {}",
        calls, blocks_used, uncovered, taxis
    )?;
    for t in 0..today.staff_count {
        let staff = rules.staffs[usize::from(today.staffs[t])];
        writeln!(out)?;
        writeln!(out, "{}:", text_of(rules.text, staff.name))?;
        let mut mine = [0usize; MAX_CALLS];
        let mut count = 0;
        for c in 0..today.call_count {
            if (solution.covered)(c, t) {
                mine[count] = c;
                count += 1;
            }
        }
        mine[..count].sort_unstable_by_key(|&c| ((solution.start)(c), c));
        for &c in &mine[..count] {
            let late = (solution.late)(c, t);
            let early = (solution.early)(c, t);
            out.write_str("  ")?;
            clock(out, (solution.start)(c) + late)?;
            out.write_str("-")?;
            clock(out, (solution.start)(c) + (solution.minutes)(c) - early)?;
            write!(out, "  {}  {}", user_name(c), part_of(c))?;
            if late != 0 {
                write!(out, "  late {}m", late)?;
            }
            if early != 0 {
                write!(out, "  leaves {}m early", early)?;
            }
            if (solution.taxi)(c, t) {
                out.write_str("  by taxi")?;
            }
            writeln!(out)?;
        }
    }
    writeln!(out)?;
    for u in 0..today.user_count {
        writeln!(
            out,
            "{}:",
            text_of(rules.text, rules.users[usize::from(today.users[u])].name)
        )?;
        for c in 0..today.call_count {
            if usize::from(today.calls[c].0) != u || (is_block(c) && (solution.minutes)(c) <= 0) {
                continue;
            }
            out.write_str("  ")?;
            clock(out, (solution.start)(c))?;
            out.write_str("-")?;
            clock(out, (solution.start)(c) + (solution.minutes)(c))?;
            write!(out, "  {}  ", part_of(c))?;
            let mut any = false;
            for t in 0..today.staff_count {
                if (solution.covered)(c, t) {
                    write!(
                        out,
                        "{}{}",
                        match any {
                            true => ", ",
                            false => "",
                        },
                        text_of(rules.text, rules.staffs[usize::from(today.staffs[t])].name)
                    )?;
                    any = true;
                }
            }
            if !any {
                out.write_str("NOBODY")?;
            }
            writeln!(out)?;
        }
    }
    Ok(())
}
