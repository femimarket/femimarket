pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct TravelComputeJourneyDto {
    presence_mask: u64,
    pub from_lat: f64,
    pub from_long: f64,
    pub to_lat: f64,
    pub to_long: f64,
    departure_time: i64,
    pub date: i32,
    pub travel_mins: i32,
    pub transport: u8,
    _pad: [u8; 7],
}
impl TravelComputeJourneyDto {
    pub const TRANSPORT_PUBLIC: u8 = 0;
    pub const TRANSPORT_CAR1: u8 = 1;
    pub const TRANSPORT_SCOOTER0: u8 = 2;
    pub const TRANSPORT_BIKE0: u8 = 3;
    pub const MASK_DEPARTURE_TIME: u64 = 1 << 0;
    #[inline(always)]
    pub fn departure_time(&self) -> Option<i64> {
        if (self.presence_mask & Self::MASK_DEPARTURE_TIME) != 0 {
            Some(self.departure_time)
        } else {
            None
        }
    }
    #[inline(always)]
    pub fn set_departure_time(&mut self, departure_time: Option<i64>) {
        match departure_time {
            Some(value) => {
                self.departure_time = value;
                self.presence_mask |= Self::MASK_DEPARTURE_TIME;
            }
            None => {
                self.departure_time = 0;
                self.presence_mask &= !Self::MASK_DEPARTURE_TIME;
            }
        }
    }
}
