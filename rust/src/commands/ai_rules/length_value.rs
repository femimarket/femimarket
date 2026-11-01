pub(super) fn length_value(word: &[u8]) -> Option<u32> {
    let mut total = 0u32;
    let mut number = 0u32;
    let mut has_number = false;
    let mut seen_h = false;
    let mut seen_m = false;
    for &letter in word {
        if letter.is_ascii_digit() {
            number = number
                .saturating_mul(10)
                .saturating_add(u32::from(letter - b'0'));
            has_number = true;
        } else if letter == b'h' && has_number && !seen_h && !seen_m {
            total = total.saturating_add(number.saturating_mul(60));
            number = 0;
            has_number = false;
            seen_h = true;
        } else if letter == b'm' && has_number && !seen_m {
            total = total.saturating_add(number);
            number = 0;
            has_number = false;
            seen_m = true;
        } else {
            return None;
        }
    }
    match (has_number, seen_h || seen_m) {
        (false, true) => Some(total),
        _ => None,
    }
}
