use crate::{ServiceUser, Slot};

pub const CHAN: ServiceUser = ServiceUser {
    id: 24,
    /// at most 4 different carers in one day
    distinct_staff_per_day: 4,
    /// no limit
    staff_call_per_day: 0,
    slots: &[
        /// Monday morning, starts 08:00 to 10:00, 6 hours, one carer, ideal start 08:00, with permission 08:00 to 10:30
        Slot { id: 711, availability: 0, ideal_start: 480, earliest_start: 480, latest_start: 600, duration_mins: 360, permissioned_from: 480, permissioned_to: 630, weight: 7, max_late_mins: 60, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Monday lunch, starts 13:00 to 14:30, 6 hours 30 minutes, one carer
        Slot { id: 712, availability: 1, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 390, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 60, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Tuesday morning, starts 08:00, 5 hours, one carer
        Slot { id: 716, availability: 5, ideal_start: 0, earliest_start: 480, latest_start: 480, duration_mins: 300, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Tuesday lunch, starts 13:00, 6 hours 30 minutes, one carer
        Slot { id: 717, availability: 6, ideal_start: 0, earliest_start: 780, latest_start: 780, duration_mins: 390, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Wednesday morning, starts 08:00, 5 hours, one carer
        Slot { id: 721, availability: 10, ideal_start: 0, earliest_start: 480, latest_start: 480, duration_mins: 300, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Wednesday lunch, starts 13:00, 6 hours 30 minutes, one carer
        Slot { id: 722, availability: 11, ideal_start: 0, earliest_start: 780, latest_start: 780, duration_mins: 390, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Thursday morning, starts 08:00, 5 hours, one carer
        Slot { id: 726, availability: 15, ideal_start: 0, earliest_start: 480, latest_start: 480, duration_mins: 300, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Thursday lunch, starts 13:00, 6 hours 30 minutes, one carer
        Slot { id: 727, availability: 16, ideal_start: 0, earliest_start: 780, latest_start: 780, duration_mins: 390, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Friday morning, starts 08:00, 5 hours, one carer
        Slot { id: 731, availability: 20, ideal_start: 0, earliest_start: 480, latest_start: 480, duration_mins: 300, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Friday lunch, starts 13:00, 6 hours 30 minutes, one carer
        Slot { id: 732, availability: 21, ideal_start: 0, earliest_start: 780, latest_start: 780, duration_mins: 390, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Saturday morning, starts 08:00, 5 hours, one carer
        Slot { id: 736, availability: 25, ideal_start: 0, earliest_start: 480, latest_start: 480, duration_mins: 300, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Saturday lunch, starts 13:00, 6 hours 30 minutes, one carer
        Slot { id: 737, availability: 26, ideal_start: 0, earliest_start: 780, latest_start: 780, duration_mins: 390, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Sunday morning, starts 08:00, 5 hours, one carer
        Slot { id: 741, availability: 30, ideal_start: 0, earliest_start: 480, latest_start: 480, duration_mins: 300, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Sunday lunch, starts 13:00, 6 hours 30 minutes, one carer
        Slot { id: 742, availability: 31, ideal_start: 0, earliest_start: 780, latest_start: 780, duration_mins: 390, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
    ],
};

pub const GAT: ServiceUser = ServiceUser {
    id: 25,
    /// no limit
    distinct_staff_per_day: 0,
    /// no limit
    staff_call_per_day: 0,
    slots: &[
        /// Monday lunch, starts 11:45 to 12:30, 30 minutes, one carer, ideal start 12:00, with permission 11:30 to 12:30
        Slot { id: 572, availability: 1, ideal_start: 720, earliest_start: 705, latest_start: 750, duration_mins: 30, permissioned_from: 690, permissioned_to: 750, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Tuesday lunch, starts 11:45 to 12:30, 30 minutes, one carer, ideal start 12:00, with permission 11:30 to 12:30
        Slot { id: 577, availability: 6, ideal_start: 720, earliest_start: 705, latest_start: 750, duration_mins: 30, permissioned_from: 690, permissioned_to: 750, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Wednesday lunch, starts 11:45 to 12:30, 30 minutes, one carer, ideal start 12:00, with permission 11:30 to 12:30
        Slot { id: 582, availability: 11, ideal_start: 720, earliest_start: 705, latest_start: 750, duration_mins: 30, permissioned_from: 690, permissioned_to: 750, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Thursday lunch, starts 11:45 to 12:30, 30 minutes, one carer, ideal start 12:00, with permission 11:30 to 12:30
        Slot { id: 587, availability: 16, ideal_start: 720, earliest_start: 705, latest_start: 750, duration_mins: 30, permissioned_from: 690, permissioned_to: 750, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Friday lunch, starts 11:45 to 12:30, 30 minutes, one carer, ideal start 12:00, with permission 11:30 to 12:30
        Slot { id: 592, availability: 21, ideal_start: 720, earliest_start: 705, latest_start: 750, duration_mins: 30, permissioned_from: 690, permissioned_to: 750, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
    ],
};

pub const GAL: ServiceUser = ServiceUser {
    id: 26,
    /// no limit
    distinct_staff_per_day: 0,
    /// no limit
    staff_call_per_day: 0,
    slots: &[
        /// Monday morning, starts 09:00 to 11:00, 30 minutes, one carer
        Slot { id: 431, availability: 0, ideal_start: 0, earliest_start: 540, latest_start: 660, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Monday tea, starts 16:30 to 17:30, 30 minutes, one carer
        Slot { id: 433, availability: 2, ideal_start: 0, earliest_start: 990, latest_start: 1050, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Tuesday morning, starts 10:52, 30 minutes, one carer
        Slot { id: 436, availability: 5, ideal_start: 0, earliest_start: 652, latest_start: 652, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Tuesday tea, starts 16:38, 30 minutes, one carer
        Slot { id: 438, availability: 7, ideal_start: 0, earliest_start: 998, latest_start: 998, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Wednesday morning, starts 09:00 to 11:00, 30 minutes, one carer
        Slot { id: 441, availability: 10, ideal_start: 0, earliest_start: 540, latest_start: 660, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Wednesday tea, starts 16:30 to 17:30, 30 minutes, one carer
        Slot { id: 443, availability: 12, ideal_start: 0, earliest_start: 990, latest_start: 1050, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Thursday morning, starts 09:00 to 11:00, 30 minutes, one carer
        Slot { id: 446, availability: 15, ideal_start: 0, earliest_start: 540, latest_start: 660, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Thursday tea, starts 16:30 to 17:30, 30 minutes, one carer
        Slot { id: 448, availability: 17, ideal_start: 0, earliest_start: 990, latest_start: 1050, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Friday morning, starts 09:00 to 11:00, 30 minutes, one carer
        Slot { id: 451, availability: 20, ideal_start: 0, earliest_start: 540, latest_start: 660, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Friday tea, starts 16:30 to 17:30, 30 minutes, one carer
        Slot { id: 453, availability: 22, ideal_start: 0, earliest_start: 990, latest_start: 1050, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Saturday morning, starts 09:00 to 11:00, 30 minutes, one carer
        Slot { id: 456, availability: 25, ideal_start: 0, earliest_start: 540, latest_start: 660, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Saturday tea, starts 16:30 to 17:30, 30 minutes, one carer
        Slot { id: 458, availability: 27, ideal_start: 0, earliest_start: 990, latest_start: 1050, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Sunday morning, starts 09:00 to 11:00, 30 minutes, one carer
        Slot { id: 461, availability: 30, ideal_start: 0, earliest_start: 540, latest_start: 660, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Sunday tea, starts 16:30 to 17:30, 30 minutes, one carer
        Slot { id: 463, availability: 32, ideal_start: 0, earliest_start: 990, latest_start: 1050, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
    ],
};

pub const JED: ServiceUser = ServiceUser {
    id: 27,
    /// no limit
    distinct_staff_per_day: 0,
    /// no limit
    staff_call_per_day: 0,
    slots: &[
        /// Monday morning, starts 09:00 to 09:45, 45 minutes, two carers, ideal start 09:30, with permission 08:45 to 09:55
        Slot { id: 116, availability: 0, ideal_start: 570, earliest_start: 540, latest_start: 585, duration_mins: 45, permissioned_from: 525, permissioned_to: 595, weight: 8, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Monday lunch, starts 12:00 to 12:45, 30 minutes, two carers, ideal start 12:30, with permission until 13:00
        Slot { id: 117, availability: 1, ideal_start: 750, earliest_start: 720, latest_start: 765, duration_mins: 30, permissioned_from: 0, permissioned_to: 780, weight: 5, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Monday tea, starts 15:30 to 16:30, 30 minutes, two carers
        Slot { id: 118, availability: 2, ideal_start: 0, earliest_start: 930, latest_start: 990, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Monday evening, starts 18:30 to 19:30, 30 minutes, two carers
        Slot { id: 119, availability: 3, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Tuesday morning, starts 09:00 to 09:45, 45 minutes, two carers, ideal start 09:30, with permission 08:45 to 09:55
        Slot { id: 121, availability: 5, ideal_start: 570, earliest_start: 540, latest_start: 585, duration_mins: 45, permissioned_from: 525, permissioned_to: 595, weight: 8, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Tuesday lunch, starts 12:00 to 12:45, 30 minutes, two carers, ideal start 12:30, with permission until 13:00
        Slot { id: 122, availability: 6, ideal_start: 750, earliest_start: 720, latest_start: 765, duration_mins: 30, permissioned_from: 0, permissioned_to: 780, weight: 5, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Tuesday tea, starts 15:30 to 16:30, 30 minutes, two carers
        Slot { id: 123, availability: 7, ideal_start: 0, earliest_start: 930, latest_start: 990, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Tuesday evening, starts 19:30, 30 minutes, two carers
        Slot { id: 124, availability: 8, ideal_start: 0, earliest_start: 1170, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Wednesday morning, starts 09:00 to 09:45, 45 minutes, two carers, ideal start 09:30, with permission 08:45 to 09:55
        Slot { id: 126, availability: 10, ideal_start: 570, earliest_start: 540, latest_start: 585, duration_mins: 45, permissioned_from: 525, permissioned_to: 595, weight: 8, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Wednesday lunch, starts 12:00 to 12:45, 30 minutes, two carers, ideal start 12:30, with permission until 13:00
        Slot { id: 127, availability: 11, ideal_start: 750, earliest_start: 720, latest_start: 765, duration_mins: 30, permissioned_from: 0, permissioned_to: 780, weight: 5, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Wednesday tea, starts 15:30 to 16:30, 30 minutes, two carers
        Slot { id: 128, availability: 12, ideal_start: 0, earliest_start: 930, latest_start: 990, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Wednesday evening, starts 18:30 to 19:30, 30 minutes, two carers
        Slot { id: 129, availability: 13, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Thursday morning, starts 09:00 to 09:45, 45 minutes, two carers, ideal start 09:30, with permission 08:45 to 09:55
        Slot { id: 131, availability: 15, ideal_start: 570, earliest_start: 540, latest_start: 585, duration_mins: 45, permissioned_from: 525, permissioned_to: 595, weight: 8, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Thursday lunch, starts 12:00 to 12:45, 30 minutes, two carers, ideal start 12:30, with permission until 13:00
        Slot { id: 132, availability: 16, ideal_start: 750, earliest_start: 720, latest_start: 765, duration_mins: 30, permissioned_from: 0, permissioned_to: 780, weight: 5, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Thursday tea, starts 15:30 to 16:30, 30 minutes, two carers
        Slot { id: 133, availability: 17, ideal_start: 0, earliest_start: 930, latest_start: 990, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Thursday evening, starts 18:30 to 19:30, 30 minutes, two carers
        Slot { id: 134, availability: 18, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Friday morning, starts 09:00 to 09:45, 45 minutes, two carers, ideal start 09:30, with permission 08:45 to 09:55
        Slot { id: 136, availability: 20, ideal_start: 570, earliest_start: 540, latest_start: 585, duration_mins: 45, permissioned_from: 525, permissioned_to: 595, weight: 8, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Friday lunch, starts 12:00 to 12:45, 30 minutes, two carers, ideal start 12:30, with permission until 13:00
        Slot { id: 137, availability: 21, ideal_start: 750, earliest_start: 720, latest_start: 765, duration_mins: 30, permissioned_from: 0, permissioned_to: 780, weight: 5, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Friday tea, starts 15:30 to 16:30, 30 minutes, two carers
        Slot { id: 138, availability: 22, ideal_start: 0, earliest_start: 930, latest_start: 990, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Friday evening, starts 18:30 to 19:30, 30 minutes, two carers
        Slot { id: 139, availability: 23, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Saturday morning, starts 09:00 to 09:45, 45 minutes, two carers, ideal start 09:30, with permission 08:45 to 09:55
        Slot { id: 141, availability: 25, ideal_start: 570, earliest_start: 540, latest_start: 585, duration_mins: 45, permissioned_from: 525, permissioned_to: 595, weight: 8, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Saturday lunch, starts 12:00 to 12:45, 30 minutes, two carers, ideal start 12:30, with permission until 13:00
        Slot { id: 142, availability: 26, ideal_start: 750, earliest_start: 720, latest_start: 765, duration_mins: 30, permissioned_from: 0, permissioned_to: 780, weight: 5, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Saturday tea, starts 15:30 to 16:30, 30 minutes, two carers
        Slot { id: 143, availability: 27, ideal_start: 0, earliest_start: 930, latest_start: 990, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Saturday evening, starts 18:30 to 19:30, 30 minutes, two carers
        Slot { id: 144, availability: 28, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Sunday morning, starts 09:00 to 09:45, 45 minutes, two carers, ideal start 09:30, with permission 08:45 to 09:55
        Slot { id: 146, availability: 30, ideal_start: 570, earliest_start: 540, latest_start: 585, duration_mins: 45, permissioned_from: 525, permissioned_to: 595, weight: 8, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Sunday lunch, starts 12:00 to 12:45, 30 minutes, two carers, ideal start 12:30, with permission until 13:00
        Slot { id: 147, availability: 31, ideal_start: 750, earliest_start: 720, latest_start: 765, duration_mins: 30, permissioned_from: 0, permissioned_to: 780, weight: 5, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Sunday tea, starts 15:30 to 16:30, 30 minutes, two carers
        Slot { id: 148, availability: 32, ideal_start: 0, earliest_start: 930, latest_start: 990, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Sunday evening, starts 18:30 to 19:30, 30 minutes, two carers
        Slot { id: 149, availability: 33, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
    ],
};

pub const JOTA: ServiceUser = ServiceUser {
    id: 28,
    /// no limit
    distinct_staff_per_day: 0,
    /// no limit
    staff_call_per_day: 0,
    slots: &[
        /// Monday morning, starts 09:00 to 10:30, 1 hour, one carer, with permission 08:45 to 10:45
        Slot { id: 221, availability: 0, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 60, permissioned_from: 525, permissioned_to: 645, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Tuesday morning, starts 09:00 to 10:30, 1 hour, one carer, with permission 08:45 to 10:45
        Slot { id: 226, availability: 5, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 60, permissioned_from: 525, permissioned_to: 645, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Wednesday morning, starts 09:00 to 10:30, 1 hour, one carer, with permission 08:45 to 10:45
        Slot { id: 231, availability: 10, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 60, permissioned_from: 525, permissioned_to: 645, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Thursday morning, starts 09:00 to 10:30, 1 hour, one carer, with permission 08:45 to 10:45
        Slot { id: 236, availability: 15, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 60, permissioned_from: 525, permissioned_to: 645, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Friday morning, starts 09:00 to 10:30, 1 hour, one carer, with permission 08:45 to 10:45
        Slot { id: 241, availability: 20, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 60, permissioned_from: 525, permissioned_to: 645, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Saturday morning, starts 09:00 to 10:30, 1 hour, one carer, with permission 08:45 to 10:45
        Slot { id: 246, availability: 25, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 60, permissioned_from: 525, permissioned_to: 645, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Sunday morning, starts 09:00 to 10:30, 1 hour, one carer, with permission 08:45 to 10:45
        Slot { id: 251, availability: 30, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 60, permissioned_from: 525, permissioned_to: 645, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
    ],
};

pub const JEN: ServiceUser = ServiceUser {
    id: 29,
    /// no limit
    distinct_staff_per_day: 0,
    /// no limit
    staff_call_per_day: 0,
    slots: &[
        /// Monday morning, starts 09:00 to 10:30, 45 minutes, two carers
        Slot { id: 396, availability: 0, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Monday lunch, starts 14:00 to 15:30, 30 minutes, two carers
        Slot { id: 397, availability: 1, ideal_start: 0, earliest_start: 840, latest_start: 930, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Monday evening, starts 18:00 to 19:30, 30 minutes, two carers
        Slot { id: 399, availability: 3, ideal_start: 0, earliest_start: 1080, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Tuesday morning, starts 09:45, 45 minutes, two carers
        Slot { id: 401, availability: 5, ideal_start: 0, earliest_start: 585, latest_start: 585, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Tuesday lunch, starts 14:15, 30 minutes, two carers
        Slot { id: 402, availability: 6, ideal_start: 0, earliest_start: 855, latest_start: 855, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Tuesday evening, starts 18:00 to 19:30, 30 minutes, two carers
        Slot { id: 404, availability: 8, ideal_start: 0, earliest_start: 1080, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Wednesday morning, starts 09:00 to 10:30, 45 minutes, two carers
        Slot { id: 406, availability: 10, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Wednesday lunch, starts 14:00 to 15:30, 30 minutes, two carers
        Slot { id: 407, availability: 11, ideal_start: 0, earliest_start: 840, latest_start: 930, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Wednesday evening, starts 18:00 to 19:30, 30 minutes, two carers
        Slot { id: 409, availability: 13, ideal_start: 0, earliest_start: 1080, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Thursday morning, starts 09:00 to 10:30, 45 minutes, two carers
        Slot { id: 411, availability: 15, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Thursday lunch, starts 14:00 to 15:30, 30 minutes, two carers
        Slot { id: 412, availability: 16, ideal_start: 0, earliest_start: 840, latest_start: 930, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Thursday evening, starts 18:00 to 19:30, 30 minutes, two carers
        Slot { id: 414, availability: 18, ideal_start: 0, earliest_start: 1080, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Friday morning, starts 09:00 to 10:30, 45 minutes, two carers
        Slot { id: 416, availability: 20, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Friday lunch, starts 14:00 to 15:30, 30 minutes, two carers
        Slot { id: 417, availability: 21, ideal_start: 0, earliest_start: 840, latest_start: 930, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Friday evening, starts 18:00 to 19:30, 30 minutes, two carers
        Slot { id: 419, availability: 23, ideal_start: 0, earliest_start: 1080, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Saturday morning, starts 09:00 to 10:30, 45 minutes, two carers
        Slot { id: 421, availability: 25, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Saturday lunch, starts 14:00 to 15:30, 30 minutes, two carers
        Slot { id: 422, availability: 26, ideal_start: 0, earliest_start: 840, latest_start: 930, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Saturday evening, starts 18:00 to 19:30, 30 minutes, two carers
        Slot { id: 424, availability: 28, ideal_start: 0, earliest_start: 1080, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Sunday morning, starts 09:00 to 10:30, 45 minutes, two carers
        Slot { id: 426, availability: 30, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Sunday lunch, starts 14:00 to 15:30, 30 minutes, two carers
        Slot { id: 427, availability: 31, ideal_start: 0, earliest_start: 840, latest_start: 930, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Sunday evening, starts 18:00 to 19:30, 30 minutes, two carers
        Slot { id: 429, availability: 33, ideal_start: 0, earliest_start: 1080, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
    ],
};

pub const JULLIET: ServiceUser = ServiceUser {
    id: 30,
    /// no limit
    distinct_staff_per_day: 0,
    /// no limit
    staff_call_per_day: 0,
    slots: &[
        /// Monday morning, starts 07:00 to 08:00, 45 minutes, two carers
        Slot { id: 186, availability: 0, ideal_start: 0, earliest_start: 420, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Monday lunch, starts 12:30 to 14:00, 30 minutes, two carers
        Slot { id: 187, availability: 1, ideal_start: 0, earliest_start: 750, latest_start: 840, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Monday tea, starts 15:00 to 16:00, 30 minutes, two carers
        Slot { id: 188, availability: 2, ideal_start: 0, earliest_start: 900, latest_start: 960, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Monday evening, starts 18:30 to 19:30, 30 minutes, two carers
        Slot { id: 189, availability: 3, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Monday night, starts 22:00, 9 hours, one carer
        Slot { id: 190, availability: 4, ideal_start: 0, earliest_start: 1320, latest_start: 1320, duration_mins: 540, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Tuesday morning, starts 07:00 to 08:00, 45 minutes, two carers
        Slot { id: 191, availability: 5, ideal_start: 0, earliest_start: 420, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Tuesday lunch, starts 13:29, 30 minutes, two carers
        Slot { id: 192, availability: 6, ideal_start: 0, earliest_start: 809, latest_start: 809, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Tuesday tea, starts 15:59, 30 minutes, two carers
        Slot { id: 193, availability: 7, ideal_start: 0, earliest_start: 959, latest_start: 959, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Tuesday evening, starts 18:59, 30 minutes, two carers
        Slot { id: 194, availability: 8, ideal_start: 0, earliest_start: 1139, latest_start: 1139, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Tuesday night, starts 22:00, 9 hours, one carer
        Slot { id: 195, availability: 9, ideal_start: 0, earliest_start: 1320, latest_start: 1320, duration_mins: 540, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Wednesday morning, starts 07:00 to 08:00, 45 minutes, two carers
        Slot { id: 196, availability: 10, ideal_start: 0, earliest_start: 420, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Wednesday lunch, starts 12:30 to 14:00, 30 minutes, two carers
        Slot { id: 197, availability: 11, ideal_start: 0, earliest_start: 750, latest_start: 840, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Wednesday tea, starts 15:00 to 16:00, 30 minutes, two carers
        Slot { id: 198, availability: 12, ideal_start: 0, earliest_start: 900, latest_start: 960, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Wednesday evening, starts 18:30 to 19:30, 30 minutes, two carers
        Slot { id: 199, availability: 13, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Wednesday night, starts 22:00, 9 hours, one carer
        Slot { id: 200, availability: 14, ideal_start: 0, earliest_start: 1320, latest_start: 1320, duration_mins: 540, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Thursday morning, starts 07:00 to 08:00, 45 minutes, two carers
        Slot { id: 201, availability: 15, ideal_start: 0, earliest_start: 420, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Thursday lunch, starts 12:30 to 14:00, 30 minutes, two carers
        Slot { id: 202, availability: 16, ideal_start: 0, earliest_start: 750, latest_start: 840, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Thursday tea, starts 15:00 to 16:00, 30 minutes, two carers
        Slot { id: 203, availability: 17, ideal_start: 0, earliest_start: 900, latest_start: 960, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Thursday evening, starts 18:30 to 19:30, 30 minutes, two carers
        Slot { id: 204, availability: 18, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Thursday night, starts 22:00, 9 hours, one carer
        Slot { id: 205, availability: 19, ideal_start: 0, earliest_start: 1320, latest_start: 1320, duration_mins: 540, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Friday morning, starts 07:00 to 08:00, 45 minutes, two carers
        Slot { id: 206, availability: 20, ideal_start: 0, earliest_start: 420, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Friday lunch, starts 12:30 to 14:00, 30 minutes, two carers
        Slot { id: 207, availability: 21, ideal_start: 0, earliest_start: 750, latest_start: 840, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Friday tea, starts 15:00 to 16:00, 30 minutes, two carers
        Slot { id: 208, availability: 22, ideal_start: 0, earliest_start: 900, latest_start: 960, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Friday evening, starts 18:30 to 19:30, 30 minutes, two carers
        Slot { id: 209, availability: 23, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Friday night, starts 22:00, 9 hours, one carer
        Slot { id: 210, availability: 24, ideal_start: 0, earliest_start: 1320, latest_start: 1320, duration_mins: 540, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Saturday morning, starts 07:00 to 08:00, 45 minutes, two carers
        Slot { id: 211, availability: 25, ideal_start: 0, earliest_start: 420, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Saturday lunch, starts 12:30 to 14:00, 30 minutes, two carers
        Slot { id: 212, availability: 26, ideal_start: 0, earliest_start: 750, latest_start: 840, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Saturday tea, starts 15:00 to 16:00, 30 minutes, two carers
        Slot { id: 213, availability: 27, ideal_start: 0, earliest_start: 900, latest_start: 960, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Saturday evening, starts 18:30 to 19:30, 30 minutes, two carers
        Slot { id: 214, availability: 28, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Saturday night, starts 22:00, 9 hours, one carer
        Slot { id: 215, availability: 29, ideal_start: 0, earliest_start: 1320, latest_start: 1320, duration_mins: 540, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Sunday morning, starts 07:00 to 08:00, 45 minutes, two carers
        Slot { id: 216, availability: 30, ideal_start: 0, earliest_start: 420, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Sunday lunch, starts 12:30 to 14:00, 30 minutes, two carers
        Slot { id: 217, availability: 31, ideal_start: 0, earliest_start: 750, latest_start: 840, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Sunday tea, starts 15:00 to 16:00, 30 minutes, two carers
        Slot { id: 218, availability: 32, ideal_start: 0, earliest_start: 900, latest_start: 960, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Sunday evening, starts 18:30 to 19:30, 30 minutes, two carers
        Slot { id: 219, availability: 33, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Sunday night, starts 22:00, 9 hours, one carer
        Slot { id: 220, availability: 34, ideal_start: 0, earliest_start: 1320, latest_start: 1320, duration_mins: 540, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
    ],
};

pub const JOY: ServiceUser = ServiceUser {
    id: 31,
    /// no limit
    distinct_staff_per_day: 0,
    /// no limit
    staff_call_per_day: 0,
    slots: &[
        /// Monday morning, starts 10:00 to 11:30, 1 hour, one carer
        Slot { id: 291, availability: 0, ideal_start: 0, earliest_start: 600, latest_start: 690, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Monday evening, starts 17:00 to 17:30, 1 hour, one carer
        Slot { id: 294, availability: 3, ideal_start: 0, earliest_start: 1020, latest_start: 1050, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Tuesday morning, starts 10:44, 1 hour, one carer
        Slot { id: 296, availability: 5, ideal_start: 0, earliest_start: 644, latest_start: 644, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Tuesday evening, starts 17:00 to 17:30, 1 hour, one carer
        Slot { id: 299, availability: 8, ideal_start: 0, earliest_start: 1020, latest_start: 1050, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Wednesday morning, starts 10:00 to 11:30, 1 hour, one carer
        Slot { id: 301, availability: 10, ideal_start: 0, earliest_start: 600, latest_start: 690, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Wednesday evening, starts 17:00 to 17:30, 1 hour, one carer
        Slot { id: 304, availability: 13, ideal_start: 0, earliest_start: 1020, latest_start: 1050, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Thursday morning, starts 10:00 to 11:30, 1 hour, one carer
        Slot { id: 306, availability: 15, ideal_start: 0, earliest_start: 600, latest_start: 690, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Thursday evening, starts 17:00 to 17:30, 1 hour, one carer
        Slot { id: 309, availability: 18, ideal_start: 0, earliest_start: 1020, latest_start: 1050, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Friday morning, starts 10:00 to 11:30, 1 hour, one carer
        Slot { id: 311, availability: 20, ideal_start: 0, earliest_start: 600, latest_start: 690, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Friday evening, starts 17:00 to 17:30, 1 hour, one carer
        Slot { id: 314, availability: 23, ideal_start: 0, earliest_start: 1020, latest_start: 1050, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Saturday morning, starts 10:00 to 11:30, 1 hour, one carer
        Slot { id: 316, availability: 25, ideal_start: 0, earliest_start: 600, latest_start: 690, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Saturday evening, starts 17:00 to 17:30, 1 hour, one carer
        Slot { id: 319, availability: 28, ideal_start: 0, earliest_start: 1020, latest_start: 1050, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Sunday morning, starts 10:00 to 11:30, 1 hour, one carer
        Slot { id: 321, availability: 30, ideal_start: 0, earliest_start: 600, latest_start: 690, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Sunday lunch, starts 11:30, 2 hours, one carer
        Slot { id: 322, availability: 31, ideal_start: 0, earliest_start: 690, latest_start: 690, duration_mins: 120, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Sunday evening, starts 17:00 to 17:30, 1 hour, one carer
        Slot { id: 324, availability: 33, ideal_start: 0, earliest_start: 1020, latest_start: 1050, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
    ],
};

pub const KAY: ServiceUser = ServiceUser {
    id: 32,
    /// no limit
    distinct_staff_per_day: 0,
    /// no limit
    staff_call_per_day: 0,
    slots: &[
        /// Monday morning, starts 08:00 to 09:30, 45 minutes, two carers, ideal start 09:00
        Slot { id: 256, availability: 0, ideal_start: 540, earliest_start: 480, latest_start: 570, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Monday lunch, starts 13:00 to 14:30, 30 minutes, one carer
        Slot { id: 257, availability: 1, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Monday evening, starts 18:30 to 19:30, 30 minutes, one carer
        Slot { id: 259, availability: 3, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Tuesday morning, starts 08:09, 45 minutes, two carers
        Slot { id: 261, availability: 5, ideal_start: 0, earliest_start: 489, latest_start: 489, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Tuesday lunch, starts 14:08, 30 minutes, one carer
        Slot { id: 262, availability: 6, ideal_start: 0, earliest_start: 848, latest_start: 848, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Tuesday evening, starts 19:00, 30 minutes, one carer
        Slot { id: 264, availability: 8, ideal_start: 0, earliest_start: 1140, latest_start: 1140, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Wednesday morning, starts 08:00 to 09:30, 45 minutes, two carers, ideal start 09:00
        Slot { id: 266, availability: 10, ideal_start: 540, earliest_start: 480, latest_start: 570, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Wednesday lunch, starts 13:00 to 14:30, 30 minutes, one carer
        Slot { id: 267, availability: 11, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Wednesday evening, starts 18:30 to 19:30, 30 minutes, one carer
        Slot { id: 269, availability: 13, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Thursday morning, starts 08:00 to 09:30, 45 minutes, two carers, ideal start 09:00
        Slot { id: 271, availability: 15, ideal_start: 540, earliest_start: 480, latest_start: 570, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Thursday lunch, starts 13:00 to 14:30, 30 minutes, one carer
        Slot { id: 272, availability: 16, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Thursday evening, starts 18:30 to 19:30, 30 minutes, one carer
        Slot { id: 274, availability: 18, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Friday morning, starts 08:00 to 09:30, 45 minutes, two carers, ideal start 09:00
        Slot { id: 276, availability: 20, ideal_start: 540, earliest_start: 480, latest_start: 570, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Friday lunch, starts 13:00 to 14:30, 30 minutes, one carer
        Slot { id: 277, availability: 21, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Friday evening, starts 18:30 to 19:30, 30 minutes, one carer
        Slot { id: 279, availability: 23, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Saturday morning, starts 08:00 to 09:30, 45 minutes, two carers, ideal start 09:00
        Slot { id: 281, availability: 25, ideal_start: 540, earliest_start: 480, latest_start: 570, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Saturday lunch, starts 13:00 to 14:30, 30 minutes, one carer
        Slot { id: 282, availability: 26, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Saturday evening, starts 18:30 to 19:30, 30 minutes, one carer
        Slot { id: 284, availability: 28, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Sunday morning, starts 08:00 to 09:30, 45 minutes, two carers, ideal start 09:00
        Slot { id: 286, availability: 30, ideal_start: 540, earliest_start: 480, latest_start: 570, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Sunday lunch, starts 13:00 to 14:30, 30 minutes, one carer
        Slot { id: 287, availability: 31, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Sunday evening, starts 18:30 to 19:30, 30 minutes, one carer
        Slot { id: 289, availability: 33, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
    ],
};

pub const MANA: ServiceUser = ServiceUser {
    id: 35,
    /// no limit
    distinct_staff_per_day: 0,
    /// no limit
    staff_call_per_day: 0,
    slots: &[
        /// Monday morning, starts 08:00 to 10:00, 1 hour, one carer
        Slot { id: 816, availability: 0, ideal_start: 0, earliest_start: 480, latest_start: 600, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Monday lunch, starts 12:30 to 14:00, 30 minutes, one carer
        Slot { id: 817, availability: 1, ideal_start: 0, earliest_start: 750, latest_start: 840, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Monday tea, starts 15:30 to 16:30, 30 minutes, one carer
        Slot { id: 818, availability: 2, ideal_start: 0, earliest_start: 930, latest_start: 990, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Monday evening, starts 19:00 to 20:00, 30 minutes, one carer
        Slot { id: 819, availability: 3, ideal_start: 0, earliest_start: 1140, latest_start: 1200, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Tuesday morning, starts 08:00, 1 hour, one carer
        Slot { id: 821, availability: 5, ideal_start: 0, earliest_start: 480, latest_start: 480, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Tuesday lunch, starts 13:30, 30 minutes, one carer
        Slot { id: 822, availability: 6, ideal_start: 0, earliest_start: 810, latest_start: 810, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Tuesday tea, starts 16:30, 30 minutes, one carer
        Slot { id: 823, availability: 7, ideal_start: 0, earliest_start: 990, latest_start: 990, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Tuesday evening, starts 19:30, 30 minutes, one carer
        Slot { id: 824, availability: 8, ideal_start: 0, earliest_start: 1170, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Wednesday morning, starts 08:00 to 10:00, 1 hour, one carer
        Slot { id: 826, availability: 10, ideal_start: 0, earliest_start: 480, latest_start: 600, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Wednesday lunch, starts 12:30 to 14:00, 30 minutes, one carer
        Slot { id: 827, availability: 11, ideal_start: 0, earliest_start: 750, latest_start: 840, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Wednesday tea, starts 15:30 to 16:30, 30 minutes, one carer
        Slot { id: 828, availability: 12, ideal_start: 0, earliest_start: 930, latest_start: 990, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Wednesday evening, starts 19:00 to 20:00, 30 minutes, one carer
        Slot { id: 829, availability: 13, ideal_start: 0, earliest_start: 1140, latest_start: 1200, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Thursday morning, starts 08:00 to 10:00, 1 hour, one carer
        Slot { id: 831, availability: 15, ideal_start: 0, earliest_start: 480, latest_start: 600, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Thursday lunch, starts 12:30 to 14:00, 30 minutes, one carer
        Slot { id: 832, availability: 16, ideal_start: 0, earliest_start: 750, latest_start: 840, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Thursday tea, starts 15:30 to 16:30, 30 minutes, one carer
        Slot { id: 833, availability: 17, ideal_start: 0, earliest_start: 930, latest_start: 990, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Thursday evening, starts 19:00 to 20:00, 30 minutes, one carer
        Slot { id: 834, availability: 18, ideal_start: 0, earliest_start: 1140, latest_start: 1200, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Friday morning, starts 08:00 to 10:00, 1 hour, one carer
        Slot { id: 836, availability: 20, ideal_start: 0, earliest_start: 480, latest_start: 600, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Friday lunch, starts 12:30 to 14:00, 30 minutes, one carer
        Slot { id: 837, availability: 21, ideal_start: 0, earliest_start: 750, latest_start: 840, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Friday tea, starts 15:30 to 16:30, 30 minutes, one carer
        Slot { id: 838, availability: 22, ideal_start: 0, earliest_start: 930, latest_start: 990, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Friday evening, starts 19:00 to 20:00, 30 minutes, one carer
        Slot { id: 839, availability: 23, ideal_start: 0, earliest_start: 1140, latest_start: 1200, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Saturday morning, starts 08:00 to 10:00, 1 hour, one carer
        Slot { id: 841, availability: 25, ideal_start: 0, earliest_start: 480, latest_start: 600, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Saturday lunch, starts 12:30 to 14:00, 30 minutes, one carer
        Slot { id: 842, availability: 26, ideal_start: 0, earliest_start: 750, latest_start: 840, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Saturday tea, starts 15:30 to 16:30, 30 minutes, one carer
        Slot { id: 843, availability: 27, ideal_start: 0, earliest_start: 930, latest_start: 990, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Saturday evening, starts 19:00 to 20:00, 30 minutes, one carer
        Slot { id: 844, availability: 28, ideal_start: 0, earliest_start: 1140, latest_start: 1200, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Sunday morning, starts 08:00 to 10:00, 1 hour, one carer
        Slot { id: 846, availability: 30, ideal_start: 0, earliest_start: 480, latest_start: 600, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Sunday lunch, starts 12:30 to 14:00, 30 minutes, one carer
        Slot { id: 847, availability: 31, ideal_start: 0, earliest_start: 750, latest_start: 840, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Sunday tea, starts 15:30 to 16:30, 30 minutes, one carer
        Slot { id: 848, availability: 32, ideal_start: 0, earliest_start: 930, latest_start: 990, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Sunday evening, starts 19:00 to 20:00, 30 minutes, one carer
        Slot { id: 849, availability: 33, ideal_start: 0, earliest_start: 1140, latest_start: 1200, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
    ],
};

pub const RAY: ServiceUser = ServiceUser {
    id: 37,
    /// no limit
    distinct_staff_per_day: 0,
    /// no limit
    staff_call_per_day: 0,
    slots: &[
        /// Monday morning, starts 08:00, 2 hours, two carers
        Slot { id: 606, availability: 0, ideal_start: 0, earliest_start: 480, latest_start: 480, duration_mins: 120, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 0, max_early_leave_min: 15, staffs_early_leave_count: 1, staffs_required: 2, gender: 0 },
        /// Monday lunch, starts 12:00, 1 hour, two carers
        Slot { id: 607, availability: 1, ideal_start: 0, earliest_start: 720, latest_start: 720, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Monday evening, starts 17:30, 1 hour, two carers
        Slot { id: 609, availability: 3, ideal_start: 0, earliest_start: 1050, latest_start: 1050, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Tuesday morning, starts 08:00, 2 hours, two carers
        Slot { id: 611, availability: 5, ideal_start: 0, earliest_start: 480, latest_start: 480, duration_mins: 120, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 0, max_early_leave_min: 15, staffs_early_leave_count: 1, staffs_required: 2, gender: 0 },
        /// Tuesday lunch, starts 12:00, 1 hour, two carers
        Slot { id: 612, availability: 6, ideal_start: 0, earliest_start: 720, latest_start: 720, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Tuesday evening, starts 17:30, 1 hour, two carers
        Slot { id: 614, availability: 8, ideal_start: 0, earliest_start: 1050, latest_start: 1050, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Wednesday morning, starts 08:00, 2 hours, two carers
        Slot { id: 616, availability: 10, ideal_start: 0, earliest_start: 480, latest_start: 480, duration_mins: 120, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 0, max_early_leave_min: 15, staffs_early_leave_count: 1, staffs_required: 2, gender: 0 },
        /// Wednesday lunch, starts 12:00, 1 hour, two carers
        Slot { id: 617, availability: 11, ideal_start: 0, earliest_start: 720, latest_start: 720, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Wednesday evening, starts 17:30, 1 hour, two carers
        Slot { id: 619, availability: 13, ideal_start: 0, earliest_start: 1050, latest_start: 1050, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Thursday morning, starts 08:00, 2 hours, two carers
        Slot { id: 621, availability: 15, ideal_start: 0, earliest_start: 480, latest_start: 480, duration_mins: 120, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 0, max_early_leave_min: 15, staffs_early_leave_count: 1, staffs_required: 2, gender: 0 },
        /// Thursday lunch, starts 12:00, 1 hour, two carers
        Slot { id: 622, availability: 16, ideal_start: 0, earliest_start: 720, latest_start: 720, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Thursday evening, starts 17:30, 1 hour, two carers
        Slot { id: 624, availability: 18, ideal_start: 0, earliest_start: 1050, latest_start: 1050, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Friday morning, starts 08:00, 2 hours, two carers
        Slot { id: 626, availability: 20, ideal_start: 0, earliest_start: 480, latest_start: 480, duration_mins: 120, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 0, max_early_leave_min: 15, staffs_early_leave_count: 1, staffs_required: 2, gender: 0 },
        /// Friday lunch, starts 12:00, 1 hour, two carers
        Slot { id: 627, availability: 21, ideal_start: 0, earliest_start: 720, latest_start: 720, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Friday evening, starts 17:30, 1 hour, two carers
        Slot { id: 629, availability: 23, ideal_start: 0, earliest_start: 1050, latest_start: 1050, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Saturday morning, starts 08:00, 2 hours, two carers
        Slot { id: 631, availability: 25, ideal_start: 0, earliest_start: 480, latest_start: 480, duration_mins: 120, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 0, max_early_leave_min: 15, staffs_early_leave_count: 1, staffs_required: 2, gender: 0 },
        /// Saturday lunch, starts 12:00, 1 hour, two carers
        Slot { id: 632, availability: 26, ideal_start: 0, earliest_start: 720, latest_start: 720, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Saturday evening, starts 17:30, 1 hour, two carers
        Slot { id: 634, availability: 28, ideal_start: 0, earliest_start: 1050, latest_start: 1050, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Sunday morning, starts 08:00, 2 hours, two carers
        Slot { id: 636, availability: 30, ideal_start: 0, earliest_start: 480, latest_start: 480, duration_mins: 120, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 0, max_early_leave_min: 15, staffs_early_leave_count: 1, staffs_required: 2, gender: 0 },
        /// Sunday lunch, starts 12:00, 1 hour, two carers
        Slot { id: 637, availability: 31, ideal_start: 0, earliest_start: 720, latest_start: 720, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Sunday evening, starts 17:30, 1 hour, two carers
        Slot { id: 639, availability: 33, ideal_start: 0, earliest_start: 1050, latest_start: 1050, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
    ],
};

pub const RHIA: ServiceUser = ServiceUser {
    id: 38,
    /// no limit
    distinct_staff_per_day: 0,
    /// no limit
    staff_call_per_day: 0,
    slots: &[
        /// Monday morning, starts 07:45 to 08:00, 45 minutes, one carer
        Slot { id: 501, availability: 0, ideal_start: 0, earliest_start: 465, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 30, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Monday lunch, starts 13:00 to 14:30, 30 minutes, one carer
        Slot { id: 502, availability: 1, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Monday evening, starts 18:30 to 19:30, 30 minutes, one carer
        Slot { id: 504, availability: 3, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Tuesday morning, starts 07:53, 45 minutes, one carer
        Slot { id: 506, availability: 5, ideal_start: 0, earliest_start: 473, latest_start: 473, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 30, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Tuesday lunch, starts 14:02, 30 minutes, one carer
        Slot { id: 507, availability: 6, ideal_start: 0, earliest_start: 842, latest_start: 842, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Tuesday evening, starts 18:36, 30 minutes, one carer
        Slot { id: 509, availability: 8, ideal_start: 0, earliest_start: 1116, latest_start: 1116, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Wednesday morning, starts 07:45 to 08:00, 45 minutes, one carer
        Slot { id: 511, availability: 10, ideal_start: 0, earliest_start: 465, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 30, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Wednesday lunch, starts 13:00 to 14:30, 30 minutes, one carer
        Slot { id: 512, availability: 11, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Wednesday evening, starts 18:30 to 19:30, 30 minutes, one carer
        Slot { id: 514, availability: 13, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Thursday morning, starts 07:45 to 08:00, 45 minutes, one carer
        Slot { id: 516, availability: 15, ideal_start: 0, earliest_start: 465, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 30, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Thursday lunch, starts 13:00 to 14:30, 30 minutes, one carer
        Slot { id: 517, availability: 16, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Thursday evening, starts 18:30 to 19:30, 30 minutes, one carer
        Slot { id: 519, availability: 18, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Friday morning, starts 07:45 to 08:00, 45 minutes, one carer
        Slot { id: 521, availability: 20, ideal_start: 0, earliest_start: 465, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 30, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Friday lunch, starts 13:00 to 14:30, 30 minutes, one carer
        Slot { id: 522, availability: 21, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Friday evening, starts 18:30 to 19:30, 30 minutes, one carer
        Slot { id: 524, availability: 23, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Saturday morning, starts 07:45 to 08:00, 45 minutes, one carer
        Slot { id: 526, availability: 25, ideal_start: 0, earliest_start: 465, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 30, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Saturday lunch, starts 13:00 to 14:30, 30 minutes, one carer
        Slot { id: 527, availability: 26, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Saturday evening, starts 18:30 to 19:30, 30 minutes, one carer
        Slot { id: 529, availability: 28, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Sunday morning, starts 07:45 to 08:00, 45 minutes, one carer
        Slot { id: 531, availability: 30, ideal_start: 0, earliest_start: 465, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 30, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Sunday lunch, starts 13:00 to 14:30, 30 minutes, one carer
        Slot { id: 532, availability: 31, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Sunday evening, starts 18:30 to 19:30, 30 minutes, one carer
        Slot { id: 534, availability: 33, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
    ],
};

pub const SARA: ServiceUser = ServiceUser {
    id: 39,
    /// no limit
    distinct_staff_per_day: 0,
    /// no limit
    staff_call_per_day: 0,
    slots: &[
        /// Monday lunch, starts 12:30, 1 hour, one carer
        Slot { id: 642, availability: 1, ideal_start: 0, earliest_start: 750, latest_start: 750, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Monday evening, starts 19:00 to 19:30, 30 minutes, one carer
        Slot { id: 644, availability: 3, ideal_start: 0, earliest_start: 1140, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Tuesday lunch, starts 12:30, 1 hour, one carer
        Slot { id: 647, availability: 6, ideal_start: 0, earliest_start: 750, latest_start: 750, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Tuesday evening, starts 19:00 to 19:30, 30 minutes, one carer
        Slot { id: 649, availability: 8, ideal_start: 0, earliest_start: 1140, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Wednesday lunch, starts 12:30, 1 hour, one carer
        Slot { id: 652, availability: 11, ideal_start: 0, earliest_start: 750, latest_start: 750, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Wednesday evening, starts 19:00 to 19:30, 30 minutes, one carer
        Slot { id: 654, availability: 13, ideal_start: 0, earliest_start: 1140, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Thursday lunch, starts 12:15 to 12:45, 1 hour, one carer, with permission until 13:00
        Slot { id: 657, availability: 16, ideal_start: 0, earliest_start: 735, latest_start: 765, duration_mins: 60, permissioned_from: 0, permissioned_to: 780, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Thursday evening, starts 19:00 to 19:30, 30 minutes, one carer
        Slot { id: 659, availability: 18, ideal_start: 0, earliest_start: 1140, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Friday lunch, starts 12:15 to 12:45, 1 hour, one carer, with permission until 13:00
        Slot { id: 662, availability: 21, ideal_start: 0, earliest_start: 735, latest_start: 765, duration_mins: 60, permissioned_from: 0, permissioned_to: 780, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Friday evening, starts 19:00 to 19:30, 30 minutes, one carer
        Slot { id: 664, availability: 23, ideal_start: 0, earliest_start: 1140, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Saturday lunch, starts 12:15 to 12:45, 1 hour, one carer, with permission until 13:00
        Slot { id: 667, availability: 26, ideal_start: 0, earliest_start: 735, latest_start: 765, duration_mins: 60, permissioned_from: 0, permissioned_to: 780, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Saturday evening, starts 19:00 to 19:30, 30 minutes, one carer
        Slot { id: 669, availability: 28, ideal_start: 0, earliest_start: 1140, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Sunday lunch, starts 12:15 to 12:45, 1 hour, one carer, with permission until 13:00
        Slot { id: 672, availability: 31, ideal_start: 0, earliest_start: 735, latest_start: 765, duration_mins: 60, permissioned_from: 0, permissioned_to: 780, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Sunday evening, starts 19:00 to 19:30, 30 minutes, one carer
        Slot { id: 674, availability: 33, ideal_start: 0, earliest_start: 1140, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
    ],
};

pub const WADE: ServiceUser = ServiceUser {
    id: 40,
    /// no limit
    distinct_staff_per_day: 0,
    /// no limit
    staff_call_per_day: 0,
    slots: &[
        /// Monday morning, starts 09:00 to 10:30, 1 hour, two carers
        Slot { id: 536, availability: 0, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Monday lunch, starts 13:00 to 14:30, 30 minutes, two carers
        Slot { id: 537, availability: 1, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Monday evening, starts 17:30 to 18:30, 30 minutes, two carers
        Slot { id: 539, availability: 3, ideal_start: 0, earliest_start: 1050, latest_start: 1110, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Tuesday morning, starts 10:30, 1 hour, two carers
        Slot { id: 541, availability: 5, ideal_start: 0, earliest_start: 630, latest_start: 630, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Tuesday lunch, starts 14:30, 30 minutes, two carers
        Slot { id: 542, availability: 6, ideal_start: 0, earliest_start: 870, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Tuesday evening, starts 17:30 to 18:30, 30 minutes, two carers
        Slot { id: 544, availability: 8, ideal_start: 0, earliest_start: 1050, latest_start: 1110, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Wednesday morning, starts 09:00 to 10:30, 1 hour, two carers
        Slot { id: 546, availability: 10, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Wednesday lunch, starts 13:00 to 14:30, 30 minutes, two carers
        Slot { id: 547, availability: 11, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Wednesday evening, starts 17:30 to 18:30, 30 minutes, two carers
        Slot { id: 549, availability: 13, ideal_start: 0, earliest_start: 1050, latest_start: 1110, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Thursday morning, starts 09:00 to 10:30, 1 hour, two carers
        Slot { id: 551, availability: 15, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Thursday lunch, starts 13:00 to 14:30, 30 minutes, two carers
        Slot { id: 552, availability: 16, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Thursday evening, starts 17:30 to 18:30, 30 minutes, two carers
        Slot { id: 554, availability: 18, ideal_start: 0, earliest_start: 1050, latest_start: 1110, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Friday morning, starts 09:00 to 10:30, 1 hour, two carers
        Slot { id: 556, availability: 20, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Friday lunch, starts 13:00 to 14:30, 30 minutes, two carers
        Slot { id: 557, availability: 21, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Friday evening, starts 17:30 to 18:30, 30 minutes, two carers
        Slot { id: 559, availability: 23, ideal_start: 0, earliest_start: 1050, latest_start: 1110, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Saturday morning, starts 09:00 to 10:30, 1 hour, two carers
        Slot { id: 561, availability: 25, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Saturday lunch, starts 13:00 to 14:30, 30 minutes, two carers
        Slot { id: 562, availability: 26, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Saturday evening, starts 17:30 to 18:30, 30 minutes, two carers
        Slot { id: 564, availability: 28, ideal_start: 0, earliest_start: 1050, latest_start: 1110, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Sunday morning, starts 09:00 to 10:30, 1 hour, two carers
        Slot { id: 566, availability: 30, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Sunday lunch, starts 13:00 to 14:30, 30 minutes, two carers
        Slot { id: 567, availability: 31, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Sunday evening, starts 17:30 to 18:30, 30 minutes, two carers
        Slot { id: 569, availability: 33, ideal_start: 0, earliest_start: 1050, latest_start: 1110, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
    ],
};

pub const EVEL: ServiceUser = ServiceUser {
    id: 41,
    /// no limit
    distinct_staff_per_day: 0,
    /// no limit
    staff_call_per_day: 0,
    slots: &[
        /// Monday morning, starts 11:00 to 12:30, 30 minutes, one carer
        Slot { id: 746, availability: 0, ideal_start: 0, earliest_start: 660, latest_start: 750, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Wednesday morning, starts 11:00 to 12:30, 30 minutes, one carer
        Slot { id: 756, availability: 10, ideal_start: 0, earliest_start: 660, latest_start: 750, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Friday morning, starts 11:00 to 12:30, 30 minutes, one carer
        Slot { id: 766, availability: 20, ideal_start: 0, earliest_start: 660, latest_start: 750, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
    ],
};

pub const KEVI: ServiceUser = ServiceUser {
    id: 5640,
    /// no limit
    distinct_staff_per_day: 0,
    /// no limit
    staff_call_per_day: 0,
    slots: &[
        /// Monday morning, starts 07:00 to 08:00, 45 minutes, two carers
        Slot { id: 5644, availability: 0, ideal_start: 0, earliest_start: 420, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Monday lunch, starts 12:30 to 14:00, 30 minutes, two carers
        Slot { id: 5646, availability: 1, ideal_start: 0, earliest_start: 750, latest_start: 840, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Monday tea, starts 15:00 to 16:00, 30 minutes, two carers
        Slot { id: 5648, availability: 2, ideal_start: 0, earliest_start: 900, latest_start: 960, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Monday evening, starts 18:30 to 19:30, 30 minutes, two carers
        Slot { id: 5650, availability: 3, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Tuesday morning, starts 07:00 to 08:00, 45 minutes, two carers
        Slot { id: 5654, availability: 5, ideal_start: 0, earliest_start: 420, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Tuesday lunch, starts 13:29, 30 minutes, two carers
        Slot { id: 5656, availability: 6, ideal_start: 0, earliest_start: 809, latest_start: 809, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Tuesday tea, starts 15:59, 30 minutes, two carers
        Slot { id: 5658, availability: 7, ideal_start: 0, earliest_start: 959, latest_start: 959, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Tuesday evening, starts 18:59, 30 minutes, two carers
        Slot { id: 5660, availability: 8, ideal_start: 0, earliest_start: 1139, latest_start: 1139, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Wednesday morning, starts 07:00 to 08:00, 45 minutes, two carers
        Slot { id: 5664, availability: 10, ideal_start: 0, earliest_start: 420, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Wednesday lunch, starts 12:30 to 14:00, 30 minutes, two carers
        Slot { id: 5666, availability: 11, ideal_start: 0, earliest_start: 750, latest_start: 840, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Wednesday tea, starts 15:00 to 16:00, 30 minutes, two carers
        Slot { id: 5668, availability: 12, ideal_start: 0, earliest_start: 900, latest_start: 960, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Wednesday evening, starts 18:30 to 19:30, 30 minutes, two carers
        Slot { id: 5670, availability: 13, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Thursday morning, starts 07:00 to 08:00, 45 minutes, two carers
        Slot { id: 5674, availability: 15, ideal_start: 0, earliest_start: 420, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Thursday lunch, starts 12:30 to 14:00, 30 minutes, two carers
        Slot { id: 5676, availability: 16, ideal_start: 0, earliest_start: 750, latest_start: 840, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Thursday tea, starts 15:00 to 16:00, 30 minutes, two carers
        Slot { id: 5678, availability: 17, ideal_start: 0, earliest_start: 900, latest_start: 960, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Thursday evening, starts 18:30 to 19:30, 30 minutes, two carers
        Slot { id: 5680, availability: 18, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Friday morning, starts 07:00 to 08:00, 45 minutes, two carers
        Slot { id: 5684, availability: 20, ideal_start: 0, earliest_start: 420, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Friday lunch, starts 12:30 to 14:00, 30 minutes, two carers
        Slot { id: 5686, availability: 21, ideal_start: 0, earliest_start: 750, latest_start: 840, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Friday tea, starts 15:00 to 16:00, 30 minutes, two carers
        Slot { id: 5688, availability: 22, ideal_start: 0, earliest_start: 900, latest_start: 960, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Friday evening, starts 18:30 to 19:30, 30 minutes, two carers
        Slot { id: 5690, availability: 23, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Saturday morning, starts 07:00 to 08:00, 45 minutes, two carers
        Slot { id: 5694, availability: 25, ideal_start: 0, earliest_start: 420, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Saturday lunch, starts 12:30 to 14:00, 30 minutes, two carers
        Slot { id: 5696, availability: 26, ideal_start: 0, earliest_start: 750, latest_start: 840, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Saturday tea, starts 15:00 to 16:00, 30 minutes, two carers
        Slot { id: 5698, availability: 27, ideal_start: 0, earliest_start: 900, latest_start: 960, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Saturday evening, starts 18:30 to 19:30, 30 minutes, two carers
        Slot { id: 5700, availability: 28, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Sunday morning, starts 07:00 to 08:00, 45 minutes, two carers
        Slot { id: 5704, availability: 30, ideal_start: 0, earliest_start: 420, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Sunday lunch, starts 12:30 to 14:00, 30 minutes, two carers
        Slot { id: 5706, availability: 31, ideal_start: 0, earliest_start: 750, latest_start: 840, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Sunday tea, starts 15:00 to 16:00, 30 minutes, two carers
        Slot { id: 5708, availability: 32, ideal_start: 0, earliest_start: 900, latest_start: 960, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
        /// Sunday evening, starts 18:30 to 19:30, 30 minutes, two carers
        Slot { id: 5710, availability: 33, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
    ],
};

pub const RAMA: ServiceUser = ServiceUser {
    id: 31413,
    /// no limit
    distinct_staff_per_day: 0,
    /// no limit
    staff_call_per_day: 0,
    slots: &[
        /// Monday morning, starts 08:45 to 09:15, 1 hour, one carer, ideal start 09:00
        Slot { id: 31417, availability: 0, ideal_start: 540, earliest_start: 525, latest_start: 555, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Monday tea, starts 16:45 to 17:15, 45 minutes, one carer, ideal start 17:00
        Slot { id: 31421, availability: 2, ideal_start: 1020, earliest_start: 1005, latest_start: 1035, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Tuesday morning, starts 08:45 to 09:15, 1 hour, one carer, ideal start 09:00
        Slot { id: 31427, availability: 5, ideal_start: 540, earliest_start: 525, latest_start: 555, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Tuesday tea, starts 16:45 to 17:15, 45 minutes, one carer, ideal start 17:00
        Slot { id: 31431, availability: 7, ideal_start: 1020, earliest_start: 1005, latest_start: 1035, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Wednesday morning, starts 08:45 to 09:15, 1 hour, one carer, ideal start 09:00
        Slot { id: 31437, availability: 10, ideal_start: 540, earliest_start: 525, latest_start: 555, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Wednesday tea, starts 16:45 to 17:15, 45 minutes, one carer, ideal start 17:00
        Slot { id: 31441, availability: 12, ideal_start: 1020, earliest_start: 1005, latest_start: 1035, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Thursday morning, starts 08:45 to 09:15, 1 hour, one carer, ideal start 09:00
        Slot { id: 31447, availability: 15, ideal_start: 540, earliest_start: 525, latest_start: 555, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Thursday tea, starts 16:45 to 17:15, 45 minutes, one carer, ideal start 17:00
        Slot { id: 31451, availability: 17, ideal_start: 1020, earliest_start: 1005, latest_start: 1035, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Friday morning, starts 08:45 to 09:15, 1 hour, one carer, ideal start 09:00
        Slot { id: 31457, availability: 20, ideal_start: 540, earliest_start: 525, latest_start: 555, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Friday tea, starts 16:45 to 17:15, 45 minutes, one carer, ideal start 17:00
        Slot { id: 31461, availability: 22, ideal_start: 1020, earliest_start: 1005, latest_start: 1035, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Saturday morning, starts 08:45 to 09:15, 1 hour, one carer, ideal start 09:00
        Slot { id: 31467, availability: 25, ideal_start: 540, earliest_start: 525, latest_start: 555, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Saturday tea, starts 16:45 to 17:15, 45 minutes, one carer, ideal start 17:00
        Slot { id: 31471, availability: 27, ideal_start: 1020, earliest_start: 1005, latest_start: 1035, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Sunday morning, starts 08:45 to 09:15, 1 hour, one carer, ideal start 09:00
        Slot { id: 31477, availability: 30, ideal_start: 540, earliest_start: 525, latest_start: 555, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
        /// Sunday tea, starts 16:45 to 17:15, 45 minutes, one carer, ideal start 17:00
        Slot { id: 31481, availability: 32, ideal_start: 1020, earliest_start: 1005, latest_start: 1035, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
    ],
};
