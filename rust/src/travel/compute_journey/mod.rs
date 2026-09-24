pub mod handle;
pub mod route;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct TravelComputeJourney {
    presence_mask: u64,
    pub from_lat: f64,
    pub from_long: f64,
    pub to_lat: f64,
    pub to_long: f64,
    date: i32,
}

impl TravelComputeJourney {
    pub const MASK_DATE: u64 = 1 << 0;

    #[inline(always)]
    pub fn date(&self) -> Option<i32> {
        if (self.presence_mask & Self::MASK_DATE) != 0 {
            Some(self.date)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_date(&mut self, date: Option<i32>) {
        match date {
            Some(value) => {
                self.date = value;
                self.presence_mask |= Self::MASK_DATE;
            }
            None => {
                self.date = 0;
                self.presence_mask &= !Self::MASK_DATE;
            }
        }
    }
}
