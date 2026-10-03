#[derive(Debug)]
pub struct Shift {
    /// The user id of the carer the visit is fixed to.
    pub staff_id: u64,
    /// The user id of the service user visited.
    pub user_id: u64,
    /// The part of the day of the visit: 0 morning, 1 lunch, 2 tea, 3 evening, 4 night.
    pub availability: u8,
    /// The fixed start, in minutes from midnight.
    pub start_time: u16,
}


/// No visit is fixed to a carer on Monday.
pub const SHIFTS: &[Shift] = &[];