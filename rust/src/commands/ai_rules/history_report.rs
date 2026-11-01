use super::*;
pub(super) fn history_report(
    rules_bytes: &[u8],
    text: &[u8],
    said: &mut Written,
) -> Result<(), &'static str> {
    let mut parsed = Rules::new(rules_bytes);
    if let Err(refused) = read(rules_bytes, &mut parsed) {
        said.write_str("the rules file does not parse, so nothing was collated: ")
            .map_err(|_| OVERFLOW)?;
        write_refusal("rules", rules_bytes, &refused, said).map_err(|_| OVERFLOW)?;
        return Ok(());
    }
    let mut counts = [[0u32; 3]; MAX_STAFF];
    let bad = check_history(&parsed, text, 0, &mut counts, &mut Discard).map_err(|_| OVERFLOW)?;
    if bad != 0 {
        write!(
            said,
            "refused, nothing was collated: {} lines are wrong:\n",
            bad
        )
        .map_err(|_| OVERFLOW)?;
        check_history(&parsed, text, MISSING_LIMIT, &mut counts, said).map_err(|_| OVERFLOW)?;
        return Ok(());
    }
    for index in 0..parsed.staff_count {
        let [calls, completed, on_time] = counts[index];
        if index != 0 {
            said.write_str("\n").map_err(|_| OVERFLOW)?;
        }
        match calls {
            0 => {
                write!(
                    said,
                    "{}: no history",
                    text_of(rules_bytes, parsed.staffs[index].name)
                )
            }
            calls => {
                write!(
                    said,
                    "{}: {} calls, {} completed, {} on time",
                    text_of(rules_bytes, parsed.staffs[index].name),
                    calls,
                    completed,
                    on_time
                )
            }
        }
        .map_err(|_| OVERFLOW)?;
    }
    Ok(())
}
