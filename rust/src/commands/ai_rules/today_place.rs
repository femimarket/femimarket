use super::*;
pub fn today_place<'a>(rules: &Rules<'a>, day: &Day, name: &[u8]) -> Option<usize> {
    for position in 0..day.staff_count {
        let staff = rules.staffs[usize::from(day.staffs[position])];
        if &rules.text[staff.name.0..staff.name.1] == name {
            return Some(position);
        }
    }
    for position in 0..day.user_count {
        let user = rules.users[usize::from(day.users[position])];
        if &rules.text[user.name.0..user.name.1] == name {
            return Some(day.staff_count + position);
        }
    }
    None
}
