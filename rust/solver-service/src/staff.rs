/// A part of the day, as one bit of a day's five.
pub const MORNING: u64 = 1 << 0;
pub const LUNCH: u64 = 1 << 1;
pub const TEA: u64 = 1 << 2;
pub const EVENING: u64 = 1 << 3;
pub const NIGHT: u64 = 1 << 4;

/// A day, as the number of bits its five parts are shifted by.
pub const MONDAY: u64 = 0;
pub const TUESDAY: u64 = 5;
pub const WEDNESDAY: u64 = 10;
pub const THURSDAY: u64 = 15;
pub const FRIDAY: u64 = 20;
pub const SATURDAY: u64 = 25;
pub const SUNDAY: u64 = 30;

#[derive(Debug)]
pub struct Staff {
    /// The user id in the care data.
    pub id: u64,
    /// The parts of the week worked, one bit each: the parts of a day, shifted by the day.
    pub availability: u64,
    /// How long a break lasts, in minutes. 0 = none.
    pub break_mins: u16,
    /// The most minutes of work in one stretch before a break is required. 0 = none.
    pub break_required_after_mins: u16,
    /// How the carer travels: 0 public transport, 1 car, 2 scooter, 3 bike.
    pub transport: u8,
    /// The carer's gender: 0 female, 1 male.
    pub gender: u8,
}

pub const AMBI: Staff = Staff {
    id: 5,
    availability: 0,
    /// a 30 minute break
    break_mins: 30,
    /// after 6 hours of work in one stretch
    break_required_after_mins: 360,
    /// public transport
    transport: 0,
    /// female
    gender: 0,
};

pub const ARI: Staff = Staff {
    id: 6,
    availability: (MORNING | LUNCH | TEA | EVENING) << TUESDAY
        | (MORNING | LUNCH | TEA | EVENING) << WEDNESDAY
        | (MORNING | LUNCH | TEA | EVENING) << THURSDAY
        | (MORNING | LUNCH | TEA | EVENING) << FRIDAY
        | (MORNING | LUNCH | TEA | EVENING) << SATURDAY
        | (MORNING | LUNCH | TEA | EVENING) << SUNDAY,
    /// a 30 minute break
    break_mins: 30,
    /// after 6 hours of work in one stretch
    break_required_after_mins: 360,
    /// public transport
    transport: 0,
    /// female
    gender: 0,
};

pub const BAT: Staff = Staff {
    id: 7,
    availability: (MORNING | LUNCH | TEA | EVENING) << MONDAY
        | (MORNING | LUNCH | TEA | EVENING) << TUESDAY
        | (MORNING | LUNCH | TEA | EVENING) << WEDNESDAY
        | (MORNING | LUNCH | TEA | EVENING) << THURSDAY
        | (MORNING | LUNCH | TEA | EVENING) << FRIDAY
        | (MORNING | LUNCH | TEA | EVENING) << SATURDAY
        | (MORNING | LUNCH | TEA | EVENING) << SUNDAY,
    /// a 60 minute break
    break_mins: 60,
    /// after 6 hours of work in one stretch
    break_required_after_mins: 360,
    /// car
    transport: 1,
    /// female
    gender: 0,
};

pub const CHID: Staff = Staff {
    id: 8,
    availability: 0,
    /// none
    break_mins: 0,
    /// none
    break_required_after_mins: 0,
    /// public transport
    transport: 0,
    /// female
    gender: 0,
};

pub const DEWA: Staff = Staff {
    id: 9,
    availability: 0,
    /// a 30 minute break
    break_mins: 30,
    /// after 6 hours of work in one stretch
    break_required_after_mins: 360,
    /// public transport
    transport: 0,
    /// female
    gender: 0,
};

pub const DIAN: Staff = Staff {
    id: 10,
    availability: 0,
    /// a 60 minute break
    break_mins: 60,
    /// after 6 hours of work in one stretch
    break_required_after_mins: 360,
    /// car
    transport: 1,
    /// female
    gender: 0,
};

pub const LYN: Staff = Staff {
    id: 11,
    availability: (MORNING | LUNCH | TEA | EVENING) << MONDAY
        | (MORNING | LUNCH | TEA | EVENING) << TUESDAY
        | (MORNING | LUNCH | TEA | EVENING) << WEDNESDAY
        | (MORNING | LUNCH | TEA | EVENING) << THURSDAY
        | (MORNING | LUNCH | TEA | EVENING) << FRIDAY
        | (MORNING | LUNCH | TEA | EVENING) << SUNDAY,
    /// a 60 minute break
    break_mins: 60,
    /// after 6 hours of work in one stretch
    break_required_after_mins: 360,
    /// car
    transport: 1,
    /// female
    gender: 0,
};

pub const EMMA: Staff = Staff {
    id: 12,
    availability: 0,
    /// none
    break_mins: 0,
    /// none
    break_required_after_mins: 0,
    /// public transport
    transport: 0,
    /// female
    gender: 0,
};

pub const FREYA: Staff = Staff {
    id: 13,
    availability: (MORNING | LUNCH | TEA | EVENING) << MONDAY
        | (MORNING | LUNCH | TEA | EVENING) << WEDNESDAY
        | (MORNING | LUNCH | TEA | EVENING) << THURSDAY
        | (MORNING | LUNCH | TEA | EVENING) << FRIDAY
        | (MORNING | LUNCH | TEA | EVENING) << SATURDAY
        | (MORNING | LUNCH | TEA | EVENING) << SUNDAY,
    /// a 60 minute break
    break_mins: 60,
    /// after 6 hours of work in one stretch
    break_required_after_mins: 360,
    /// car
    transport: 1,
    /// female
    gender: 0,
};

pub const FLOR: Staff = Staff {
    id: 14,
    availability: 0,
    /// a 30 minute break
    break_mins: 30,
    /// after 6 hours of work in one stretch
    break_required_after_mins: 360,
    /// public transport
    transport: 0,
    /// female
    gender: 0,
};

pub const GAB: Staff = Staff {
    id: 15,
    availability: (MORNING | LUNCH | TEA | EVENING) << MONDAY
        | (MORNING | LUNCH | TEA | EVENING) << TUESDAY
        | (MORNING | LUNCH | TEA | EVENING) << THURSDAY
        | (MORNING | LUNCH | TEA | EVENING) << FRIDAY
        | (MORNING | LUNCH | TEA | EVENING) << SATURDAY
        | (MORNING | LUNCH | TEA | EVENING) << SUNDAY,
    /// a 30 minute break
    break_mins: 30,
    /// after 6 hours of work in one stretch
    break_required_after_mins: 360,
    /// public transport
    transport: 0,
    /// female
    gender: 0,
};

pub const TINA: Staff = Staff {
    id: 16,
    availability: (MORNING | LUNCH | TEA | EVENING) << MONDAY
        | (MORNING | LUNCH | TEA | EVENING) << TUESDAY
        | (MORNING | LUNCH | TEA | EVENING) << WEDNESDAY
        | (MORNING | LUNCH | TEA | EVENING) << FRIDAY
        | (MORNING | LUNCH | TEA | EVENING) << SATURDAY
        | (MORNING | LUNCH | TEA | EVENING) << SUNDAY,
    /// a 30 minute break
    break_mins: 30,
    /// after 6 hours of work in one stretch
    break_required_after_mins: 360,
    /// public transport
    transport: 0,
    /// female
    gender: 0,
};

pub const LINS: Staff = Staff {
    id: 17,
    availability: 0,
    /// a 60 minute break
    break_mins: 60,
    /// after 6 hours of work in one stretch
    break_required_after_mins: 360,
    /// car
    transport: 1,
    /// female
    gender: 0,
};

pub const LISA: Staff = Staff {
    id: 18,
    availability: (MORNING | LUNCH | TEA | EVENING) << TUESDAY
        | (MORNING | LUNCH | TEA | EVENING) << WEDNESDAY
        | (MORNING | LUNCH | TEA | EVENING) << THURSDAY
        | (MORNING | LUNCH | TEA | EVENING) << FRIDAY
        | (MORNING | LUNCH | TEA | EVENING) << SATURDAY
        | (MORNING | LUNCH | TEA | EVENING) << SUNDAY,
    /// a 30 minute break
    break_mins: 30,
    /// after 6 hours of work in one stretch
    break_required_after_mins: 360,
    /// public transport
    transport: 0,
    /// female
    gender: 0,
};

pub const SURA: Staff = Staff {
    id: 19,
    availability: (MORNING | LUNCH | TEA | EVENING) << MONDAY
        | (MORNING | LUNCH | TEA | EVENING) << TUESDAY
        | (MORNING | LUNCH | TEA | EVENING) << WEDNESDAY
        | (MORNING | LUNCH | TEA | EVENING) << FRIDAY
        | (MORNING | LUNCH | TEA | EVENING) << SATURDAY
        | (MORNING | LUNCH | TEA | EVENING) << SUNDAY,
    /// a 30 minute break
    break_mins: 30,
    /// after 6 hours of work in one stretch
    break_required_after_mins: 360,
    /// public transport
    transport: 0,
    /// female
    gender: 0,
};

pub const VICT: Staff = Staff {
    id: 20,
    availability: 0,
    /// a 30 minute break
    break_mins: 30,
    /// after 6 hours of work in one stretch
    break_required_after_mins: 360,
    /// public transport
    transport: 0,
    /// female
    gender: 0,
};

pub const MANJ: Staff = Staff {
    id: 22,
    availability: 0,
    /// a 60 minute break
    break_mins: 60,
    /// after 6 hours of work in one stretch
    break_required_after_mins: 360,
    /// car
    transport: 1,
    /// female
    gender: 0,
};
