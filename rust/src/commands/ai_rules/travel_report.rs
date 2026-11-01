use super::*;
pub(super) fn travel_report(
    rules_bytes: &[u8],
    text: &[u8],
    canonical: &mut Written,
    said: &mut Written,
) -> Result<bool, &'static str> {
    let mut parsed = Rules::new(rules_bytes);
    if let Err(refused) = read(rules_bytes, &mut parsed) {
        said.write_str("the rules file does not parse, so the travel file was not written: ")
            .map_err(|_| OVERFLOW)?;
        write_refusal("rules", rules_bytes, &refused, said).map_err(|_| OVERFLOW)?;
        return Ok(false);
    }
    let bad = check_journeys(&parsed, text, 0, &mut Discard).map_err(|_| OVERFLOW)?;
    if bad != 0 {
        write!(
            said,
            "refused, the travel file is unchanged: {} lines are wrong:\n",
            bad
        )
        .map_err(|_| OVERFLOW)?;
        check_journeys(&parsed, text, MISSING_LIMIT, said).map_err(|_| OVERFLOW)?;
        return Ok(false);
    }
    let mut journeys = Journeys::new();
    read_journeys(&parsed, text, &mut journeys);
    write_journeys(&parsed, &journeys, canonical)
        .map_err(|_| "the travel file is longer than 65,536 bytes")?;
    write!(
        said,
        "written: {} journeys",
        canonical.text().lines().count()
    )
    .map_err(|_| OVERFLOW)?;
    for day in 0..7u8 {
        let missing =
            missing_journeys(&parsed, day, &journeys, 0, &mut Discard).map_err(|_| OVERFLOW)?;
        if missing != 0 {
            write!(
                said,
                "\n{}: {} journeys still needed, such as:\n",
                DAYS[usize::from(day)],
                missing
            )
            .map_err(|_| OVERFLOW)?;
            missing_journeys(&parsed, day, &journeys, 5, said).map_err(|_| OVERFLOW)?;
        }
    }
    Ok(true)
}
