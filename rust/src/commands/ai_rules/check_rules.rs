use super::*;
pub fn check_rules(bytes: &[u8], said: &mut Written) -> Result<bool, &'static str> {
    let mut parsed = Rules::new(bytes);
    if let Err(refused) = read(bytes, &mut parsed) {
        said.write_str("refused, the file is unchanged: ")
            .map_err(|_| OVERFLOW)?;
        write_refusal("rules", bytes, &refused, said).map_err(|_| OVERFLOW)?;
        return Ok(false);
    }
    let journeys = Journeys::new();
    for day in 0..7u8 {
        if let Err(refused) = dzn(&parsed, day, &journeys, &mut Discard) {
            said.write_str("refused, the file is unchanged: ")
                .map_err(|_| OVERFLOW)?;
            write_refusal("rules", bytes, &refused, said).map_err(|_| OVERFLOW)?;
            return Ok(false);
        }
    }
    Ok(true)
}
