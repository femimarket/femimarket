use super::*;
pub fn rota_report(
    rules_bytes: &[u8],
    day: usize,
    stdout: &[u8],
    stderr: &[u8],
    rota_solve_seconds: u64,
    said: &mut Written,
) -> Result<(), &'static str> {
    if stdout
        .windows(23)
        .any(|window| window == b"=====UNSATISFIABLE=====")
    {
        write!(
            said,
            "no rota: no rota can obey every rule on {}; a rule, a window or a journey makes it impossible",
            DAYS[day]
        )
            .map_err(|_| OVERFLOW)?;
        return Ok(());
    }
    let (open, close) = match (
        stdout.iter().rposition(|&b| b == b'{'),
        stdout.iter().rposition(|&b| b == b'}'),
    ) {
        (Some(open), Some(close)) if close > open => (open, close),
        _ => {
            tracing::Span::current().record(
                "message",
                tracing::field::display(match std::str::from_utf8(stderr) {
                    Ok(text) => text,
                    Err(_) => "the solver's error is not text",
                }),
            );
            write!(
                said,
                "no rota: none was found within {} seconds",
                rota_solve_seconds
            )
            .map_err(|_| OVERFLOW)?;
            return Ok(());
        }
    };
    let solution: serde_json::Value =
        serde_json::from_slice(&stdout[open..=close]).map_err(|error| {
            tracing::Span::current().record("message", tracing::field::display(&error));
            "the solver's answer is not JSON"
        })?;
    let mut parsed = Rules::new(rules_bytes);
    read(rules_bytes, &mut parsed)
        .map_err(|_| "the rules file that was just solved does not parse")?;
    let covered = |c: usize, t: usize| solution["covered"][c][t] == serde_json::Value::Bool(true);
    let number = |value: &serde_json::Value| match value.as_i64() {
        Some(number) => number,
        None => 0,
    };
    let start = |c: usize| number(&solution["start_time"][c]);
    let minutes = |c: usize| number(&solution["minutes"][c]);
    let uncovered = |c: usize| number(&solution["uncovered"][c]);
    let late = |c: usize, t: usize| number(&solution["late_mins"][c][t]);
    let early = |c: usize, t: usize| number(&solution["early_leave_min"][c][t]);
    let taxi = |c: usize, t: usize| solution["taxi_journey"][c][t] == serde_json::Value::Bool(true);
    let found = Solution {
        penalty: number(&solution["penalty"]),
        complete: stdout.windows(10).any(|window| window == b"=========="),
        covered: &covered,
        start: &start,
        minutes: &minutes,
        uncovered: &uncovered,
        late: &late,
        early: &early,
        taxi: &taxi,
    };
    rota_text(&parsed, day as u8, &found, said).map_err(|_| "the rota is longer than 32,768 bytes")
}
