use super::*;
pub fn summary<'a>(rules: &Rules<'a>, day: u8, out: &mut impl Write) -> std::fmt::Result {
    let today = day_of(rules, day);
    let calls = (0..today.call_count)
        .filter(|&c| today.calls[c].1 != BLOCK_LINE)
        .count();
    let seats: u32 = (0..today.call_count)
        .filter(|&c| today.calls[c].1 != BLOCK_LINE)
        .map(|c| rules.lines[usize::from(today.calls[c].1)].carers)
        .sum();
    let blocks = today.call_count - calls;
    write!(
        out,
        "{}, day {}: staff {}, service users {}, calls {}, seats {}, blocks {}, places {}",
        text_of(rules.text, rules.provider),
        DAYS[usize::from(day)],
        today.staff_count,
        today.user_count,
        calls,
        seats,
        blocks,
        today.staff_count + today.user_count
    )
}
