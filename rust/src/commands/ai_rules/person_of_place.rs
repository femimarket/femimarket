use super::*;
pub fn person_of_place(rules: &Rules<'_>, day: &Day, place: usize) -> usize {
    match place < day.staff_count {
        true => usize::from(day.staffs[place]),
        false => rules.staff_count + usize::from(day.users[place - day.staff_count]),
    }
}
