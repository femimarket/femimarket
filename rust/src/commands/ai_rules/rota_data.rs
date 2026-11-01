use super::*;
pub fn rota_data(
    rules_bytes: &[u8],
    travel_bytes: &[u8],
    day: usize,
    data: &mut Written,
    said: &mut Written,
) -> Result<bool, &'static str> {
    let mut parsed = Rules::new(rules_bytes);
    if let Err(refused) = read(rules_bytes, &mut parsed) {
        said.write_str("the rules file does not parse: ")
            .map_err(|_| OVERFLOW)?;
        write_refusal("rules", rules_bytes, &refused, said).map_err(|_| OVERFLOW)?;
        return Ok(false);
    }
    let mut journeys = Journeys::new();
    read_journeys(&parsed, travel_bytes, &mut journeys);
    let missing =
        missing_journeys(&parsed, day as u8, &journeys, 0, &mut Discard).map_err(|_| OVERFLOW)?;
    if missing != 0 {
        write!(
            said,
            "no rota: {} journeys of {} are missing from the travel file, such as:\n",
            missing, DAYS[day]
        )
        .map_err(|_| OVERFLOW)?;
        missing_journeys(&parsed, day as u8, &journeys, MISSING_LIMIT, said)
            .map_err(|_| OVERFLOW)?;
        return Ok(false);
    }
    if let Err(refused) = dzn(&parsed, day as u8, &journeys, data) {
        said.write_str("no rota: ").map_err(|_| OVERFLOW)?;
        write_refusal("rules", rules_bytes, &refused, said).map_err(|_| OVERFLOW)?;
        return Ok(false);
    }
    Ok(true)
}
