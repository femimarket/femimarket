use super::*;
pub fn write_journeys<'a>(
    rules: &Rules<'a>,
    journeys: &Journeys,
    out: &mut impl Write,
) -> std::fmt::Result {
    let people = rules.staff_count + rules.user_count;
    for here in 0..people {
        for there in 0..people {
            if here == there
                || journeys.minutes[here][there]
                    .iter()
                    .all(|&minutes| minutes == ABSENT)
            {
                continue;
            }
            write!(
                out,
                "{} to {}:",
                text_of(rules.text, person_name(rules, here)),
                text_of(rules.text, person_name(rules, there))
            )?;
            let mut first = true;
            for way in 0..4 {
                if journeys.minutes[here][there][way] != ABSENT {
                    write!(
                        out,
                        "{} {} {} minutes",
                        match first {
                            true => "",
                            false => ",",
                        },
                        WAY_NAMES[way],
                        journeys.minutes[here][there][way]
                    )?;
                    first = false;
                }
            }
            writeln!(out)?;
        }
    }
    Ok(())
}
