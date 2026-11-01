use super::*;
pub fn solve_days(rules_bytes: &[u8]) -> Result<u8, &'static str> {
    let mut parsed = Rules::new(rules_bytes);
    read(rules_bytes, &mut parsed)
        .map_err(|_| "the rules file with the dials applied does not parse")?;
    Ok(parsed.solve)
}
