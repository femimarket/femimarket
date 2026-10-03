pub mod shift;
pub mod staff;
pub mod travel;
pub mod user;
pub mod weight;
pub mod whitelist;



#[derive(Debug)]
pub struct Slot {
    /// The slot's id in the care data.
    pub id: u64,
    /// The day and the part of the day as one number, day x 5 + part: 0 to 4 are Monday morning, lunch, tea, evening, night; 5 to 9 Tuesday; up to 30 to 34 Sunday.
    pub availability: u8,
    /// The ideal start time to aim for, in minutes from midnight. 0 = none.
    pub ideal_start: u16,
    /// The earliest the visit can start without notifying the service user, in minutes from midnight.
    pub earliest_start: u16,
    /// The latest the visit can start without notifying the service user, in minutes from midnight.
    pub latest_start: u16,
    /// How long the visit lasts, in minutes.
    pub duration_mins: u16,
    /// The earliest the visit can be moved to with the service user's permission, in minutes from midnight. 0 = none.
    pub permissioned_from: u16,
    /// The latest the visit can be moved to with the service user's permission, in minutes from midnight. 0 = none.
    pub permissioned_to: u16,
    /// How critical cover is, from 1 (bad but recoverable) to 10 (irreversible damage).
    pub weight: u8,
    /// The most minutes a carer may arrive late.
    pub max_late_mins: u8,
    /// The most minutes a carer may leave early. 0 = not at all.
    pub max_early_leave_min: u8,
    /// How many carers may leave early.
    pub staffs_early_leave_count: u8,
    /// How many carers the visit needs at the same time.
    pub staffs_required: u8,
    /// The carer's gender the visit asks for: 0 female, 1 male.
    pub gender: u8,
}

#[derive(Debug)]
pub struct ServiceUser {
    /// The user id in the care data.
    pub id: u64,
    /// The most different carers that may visit in one day. 0 = no limit.
    pub distinct_staff_per_day: u8,
    /// The most of this service user's visits one carer may do in a day. 0 = no limit.
    pub staff_call_per_day: u8,
    /// The visits of the week.
    pub slots: &'static [Slot],
}

impl ServiceUser {
    /// The id of this service user's slot on that day and part of the day, as `staff.rs` names them.
    pub const fn slot(&self, day: u64, part: u64) -> u64 {
        let availability = (day + part.trailing_zeros() as u64) as u8;
        let mut index = 0;
        while index < self.slots.len() {
            if self.slots[index].availability == availability {
                return self.slots[index].id;
            }
            index += 1;
        }
        panic!("the service user has no slot on that day and part")
    }
}
