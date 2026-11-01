use super::*;
pub(super) fn line_of_part(rules: &Rules<'_>, user: usize, day: u8, part: u8) -> u16 {
    let found = rules.users[user];
    for offset in 0..usize::from(found.line_count) {
        let index = usize::from(found.first_line) + offset;
        if rules.lines[index].days & (1 << day) != 0 && rules.lines[index].part == part {
            return index as u16;
        }
    }
    BLOCK_LINE
}
