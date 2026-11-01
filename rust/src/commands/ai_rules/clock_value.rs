pub(super) fn clock_value(word: &str) -> Option<u32> {
    let (clock, extra) = match word.strip_suffix("+1") {
        Some(clock) => (clock.as_bytes(), 1440),
        None => (word.as_bytes(), 0),
    };
    if clock.len() != 5
        || clock[2] != b':'
        || !clock[0].is_ascii_digit()
        || !clock[1].is_ascii_digit()
        || !clock[3].is_ascii_digit()
        || !clock[4].is_ascii_digit()
    {
        return None;
    }
    Some(
        u32::from(clock[0] - b'0') * 600
            + u32::from(clock[1] - b'0') * 60
            + u32::from(clock[3] - b'0') * 10
            + u32::from(clock[4] - b'0')
            + extra,
    )
}
