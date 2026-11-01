use super::*;
pub fn person_name<'a>(rules: &Rules<'a>, index: usize) -> (usize, usize) {
    match index < rules.staff_count {
        true => rules.staffs[index].name,
        false => rules.users[index - rules.staff_count].name,
    }
}
