use super::*;
pub fn day_of<'a>(rules: &Rules<'a>, day: u8) -> Day {
    let mut found = Day {
        staffs: [0; MAX_STAFF],
        staff_count: 0,
        users: [0; MAX_USERS],
        user_count: 0,
        calls: [(0, 0); MAX_CALLS],
        call_count: 0,
    };
    for index in 0..rules.staff_count {
        if rules.staffs[index].works[usize::from(day)] != 0 {
            found.staffs[found.staff_count] = index as u16;
            found.staff_count += 1;
        }
    }
    for index in 0..rules.user_count {
        let user = rules.users[index];
        let lines = &rules.lines[usize::from(user.first_line)
            ..usize::from(user.first_line) + usize::from(user.line_count)];
        if user.cover.is_some() || lines.iter().any(|line| line.days & (1 << day) != 0) {
            let position = found.user_count;
            found.users[position] = index as u16;
            found.user_count += 1;
            for (offset, line) in lines.iter().enumerate() {
                if line.days & (1 << day) != 0 {
                    found.calls[found.call_count] =
                        (position as u16, user.first_line + offset as u16);
                    found.call_count += 1;
                }
            }
            if user.cover.is_some() {
                for _ in 0..BLOCKS {
                    found.calls[found.call_count] = (position as u16, BLOCK_LINE);
                    found.call_count += 1;
                }
            }
        }
    }
    found
}
