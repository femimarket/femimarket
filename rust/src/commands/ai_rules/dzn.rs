use super::*;
pub fn dzn<'a>(
    rules: &Rules<'a>,
    day: u8,
    journeys: &Journeys,
    out: &mut impl Write,
) -> Result<(), Refused> {
    let today = day_of(rules, day);
    match write_dzn(rules, &today, day, journeys, out) {
        Ok(Ok(())) => Ok(()),
        Ok(Err(refused)) => Err(refused),
        Err(_) => Err(refuse_bare(
            "the solver input could not be written",
            Show::Nothing,
            "",
            Show::Nothing,
            "",
        )),
    }
}
