use super::*;
pub(super) fn rules_summary(
    bytes: &[u8],
    travel_text: Option<&str>,
    said: &mut Written,
) -> Result<(), &'static str> {
    let mut parsed = Rules::new(bytes);
    read(bytes, &mut parsed).map_err(|_| "the rules file that was just checked does not parse")?;
    write!(
        said,
        "written: {} service users, {} care workers, {} call lines",
        parsed.user_count, parsed.staff_count, parsed.line_count
    )
    .map_err(|_| OVERFLOW)?;
    match travel_text {
        Some(travel_text) => {
            let mut journeys = Journeys::new();
            read_journeys(&parsed, travel_text.as_bytes(), &mut journeys);
            for day in 0..7u8 {
                let missing = missing_journeys(&parsed, day, &journeys, 0, &mut Discard)
                    .map_err(|_| OVERFLOW)?;
                if missing != 0 {
                    write!(
                        said, "\n{}: {} journeys still needed, such as:\n",
                        DAYS[usize::from(day)], missing
                    )
                        .map_err(|_| OVERFLOW)?;
                    missing_journeys(&parsed, day, &journeys, 5, said)
                        .map_err(|_| OVERFLOW)?;
                }
            }
        }
        None => {
            said.write_str(
                    "\nNo travel file yet: a rota needs the travel times between every two addresses of a day.",
                )
                .map_err(|_| OVERFLOW)?
        }
    }
    Ok(())
}
