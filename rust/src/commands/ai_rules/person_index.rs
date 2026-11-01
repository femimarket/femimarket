use super::*;
pub fn person_index<'a>(rules: &Rules<'a>, name: &[u8]) -> Option<usize> {
    for index in 0..rules.staff_count {
        let staff = rules.staffs[index];
        if &rules.text[staff.name.0..staff.name.1] == name {
            return Some(index);
        }
    }
    for index in 0..rules.user_count {
        let user = rules.users[index];
        if &rules.text[user.name.0..user.name.1] == name {
            return Some(rules.staff_count + index);
        }
    }
    None
}
