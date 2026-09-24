//! Every person the system knows - usertype says which kind:
//! ServiceUser or CareWorker.

pub mod handle;
pub mod route;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct UserListUser {
    pub id: u64,
    pub kind: u8,
    presence_mask: u64,
    pub user_type: u8,
    first_name: [u8; 16],
    last_name: [u8; 16],
    date_of_birth: i32,
    address_line1: [u8; 32],
    address_line2: [u8; 32],
    town: [u8; 8],
    postcode: [u8; 8],
    country: [u8; 2],
    company_id: u64,
    pub availability: u64,
    distinct_staff_per_day: i32,
    staff_call_per_day: i32,
    break_mins: i32,
    break_required_after_mins: i32,
    gender: u8,
    transport: u8,
    pub reason: [u8; 32],
    pub created_by: u64,
    pub updated_by: u64,
    pub created_at: i64,
    pub updated_at: i64,
    username: [u8; 16],
    password: [u8; 32],
}

impl UserListUser {
    pub const AVAILABILITY_MONDAY_MORNING: u64 = 1 << 0;
    pub const AVAILABILITY_MONDAY_LUNCH: u64 = 1 << 1;
    pub const AVAILABILITY_MONDAY_TEA: u64 = 1 << 2;
    pub const AVAILABILITY_MONDAY_EVENING: u64 = 1 << 3;
    pub const AVAILABILITY_MONDAY_NIGHT: u64 = 1 << 4;
    pub const AVAILABILITY_TUESDAY_MORNING: u64 = 1 << 5;
    pub const AVAILABILITY_TUESDAY_LUNCH: u64 = 1 << 6;
    pub const AVAILABILITY_TUESDAY_TEA: u64 = 1 << 7;
    pub const AVAILABILITY_TUESDAY_EVENING: u64 = 1 << 8;
    pub const AVAILABILITY_TUESDAY_NIGHT: u64 = 1 << 9;
    pub const AVAILABILITY_WEDNESDAY_MORNING: u64 = 1 << 10;
    pub const AVAILABILITY_WEDNESDAY_LUNCH: u64 = 1 << 11;
    pub const AVAILABILITY_WEDNESDAY_TEA: u64 = 1 << 12;
    pub const AVAILABILITY_WEDNESDAY_EVENING: u64 = 1 << 13;
    pub const AVAILABILITY_WEDNESDAY_NIGHT: u64 = 1 << 14;
    pub const AVAILABILITY_THURSDAY_MORNING: u64 = 1 << 15;
    pub const AVAILABILITY_THURSDAY_LUNCH: u64 = 1 << 16;
    pub const AVAILABILITY_THURSDAY_TEA: u64 = 1 << 17;
    pub const AVAILABILITY_THURSDAY_EVENING: u64 = 1 << 18;
    pub const AVAILABILITY_THURSDAY_NIGHT: u64 = 1 << 19;
    pub const AVAILABILITY_FRIDAY_MORNING: u64 = 1 << 20;
    pub const AVAILABILITY_FRIDAY_LUNCH: u64 = 1 << 21;
    pub const AVAILABILITY_FRIDAY_TEA: u64 = 1 << 22;
    pub const AVAILABILITY_FRIDAY_EVENING: u64 = 1 << 23;
    pub const AVAILABILITY_FRIDAY_NIGHT: u64 = 1 << 24;
    pub const AVAILABILITY_SATURDAY_MORNING: u64 = 1 << 25;
    pub const AVAILABILITY_SATURDAY_LUNCH: u64 = 1 << 26;
    pub const AVAILABILITY_SATURDAY_TEA: u64 = 1 << 27;
    pub const AVAILABILITY_SATURDAY_EVENING: u64 = 1 << 28;
    pub const AVAILABILITY_SATURDAY_NIGHT: u64 = 1 << 29;
    pub const AVAILABILITY_SUNDAY_MORNING: u64 = 1 << 30;
    pub const AVAILABILITY_SUNDAY_LUNCH: u64 = 1 << 31;
    pub const AVAILABILITY_SUNDAY_TEA: u64 = 1 << 32;
    pub const AVAILABILITY_SUNDAY_EVENING: u64 = 1 << 33;
    pub const AVAILABILITY_SUNDAY_NIGHT: u64 = 1 << 34;

    pub const AVAILABILITY_MONDAY: u64 = 0x1F << 0;
    pub const AVAILABILITY_TUESDAY: u64 = 0x1F << 5;
    pub const AVAILABILITY_WEDNESDAY: u64 = 0x1F << 10;
    pub const AVAILABILITY_THURSDAY: u64 = 0x1F << 15;
    pub const AVAILABILITY_FRIDAY: u64 = 0x1F << 20;
    pub const AVAILABILITY_SATURDAY: u64 = 0x1F << 25;
    pub const AVAILABILITY_SUNDAY: u64 = 0x1F << 30;

    pub const USER_TYPE_SERVICE_USER: u8 = 0;
    pub const USER_TYPE_STAFF: u8 = 1;
    pub const USER_TYPE_CANDIDATE: u8 = 2;
    pub const USER_TYPE_MANAGEMENT: u8 = 3;
    pub const USER_TYPE_COMPANY: u8 = 4;

    pub const GENDER_FEMALE: u8 = 0;
    pub const GENDER_MALE: u8 = 1;

    pub const TRANSPORT_PUBLIC: u8 = 0;
    pub const TRANSPORT_CAR1: u8 = 1;
    pub const TRANSPORT_SCOOTER0: u8 = 2;
    pub const TRANSPORT_BIKE0: u8 = 3;

    pub const MASK_DATE_OF_BIRTH: u64 = 1 << 0;
    pub const MASK_COMPANY_ID: u64 = 1 << 1;
    pub const MASK_DISTINCT_STAFF_PER_DAY: u64 = 1 << 2;
    pub const MASK_STAFF_CALL_PER_DAY: u64 = 1 << 3;
    pub const MASK_BREAK_MINS: u64 = 1 << 4;
    pub const MASK_BREAK_REQUIRED_AFTER_MINS: u64 = 1 << 5;
    pub const MASK_GENDER: u64 = 1 << 6;
    pub const MASK_TRANSPORT: u64 = 1 << 7;
    pub const MASK_FIRST_NAME: u64 = 1 << 8;
    pub const MASK_LAST_NAME: u64 = 1 << 9;
    pub const MASK_ADDRESS_LINE1: u64 = 1 << 10;
    pub const MASK_ADDRESS_LINE2: u64 = 1 << 11;
    pub const MASK_TOWN: u64 = 1 << 12;
    pub const MASK_POSTCODE: u64 = 1 << 13;
    pub const MASK_COUNTRY: u64 = 1 << 14;
    pub const MASK_USERNAME: u64 = 1 << 15;
    pub const MASK_PASSWORD: u64 = 1 << 16;

    #[inline(always)]
    pub fn first_name(&self) -> Option<[u8; 16]> {
        if (self.presence_mask & Self::MASK_FIRST_NAME) != 0 {
            Some(self.first_name)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_first_name(&mut self, first_name: Option<[u8; 16]>) {
        match first_name {
            Some(value) => {
                self.first_name = value;
                self.presence_mask |= Self::MASK_FIRST_NAME;
            }
            None => {
                self.first_name = [0; 16];
                self.presence_mask &= !Self::MASK_FIRST_NAME;
            }
        }
    }

    #[inline(always)]
    pub fn last_name(&self) -> Option<[u8; 16]> {
        if (self.presence_mask & Self::MASK_LAST_NAME) != 0 {
            Some(self.last_name)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_last_name(&mut self, last_name: Option<[u8; 16]>) {
        match last_name {
            Some(value) => {
                self.last_name = value;
                self.presence_mask |= Self::MASK_LAST_NAME;
            }
            None => {
                self.last_name = [0; 16];
                self.presence_mask &= !Self::MASK_LAST_NAME;
            }
        }
    }

    #[inline(always)]
    pub fn address_line1(&self) -> Option<[u8; 32]> {
        if (self.presence_mask & Self::MASK_ADDRESS_LINE1) != 0 {
            Some(self.address_line1)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_address_line1(&mut self, address_line1: Option<[u8; 32]>) {
        match address_line1 {
            Some(value) => {
                self.address_line1 = value;
                self.presence_mask |= Self::MASK_ADDRESS_LINE1;
            }
            None => {
                self.address_line1 = [0; 32];
                self.presence_mask &= !Self::MASK_ADDRESS_LINE1;
            }
        }
    }

    #[inline(always)]
    pub fn address_line2(&self) -> Option<[u8; 32]> {
        if (self.presence_mask & Self::MASK_ADDRESS_LINE2) != 0 {
            Some(self.address_line2)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_address_line2(&mut self, address_line2: Option<[u8; 32]>) {
        match address_line2 {
            Some(value) => {
                self.address_line2 = value;
                self.presence_mask |= Self::MASK_ADDRESS_LINE2;
            }
            None => {
                self.address_line2 = [0; 32];
                self.presence_mask &= !Self::MASK_ADDRESS_LINE2;
            }
        }
    }

    #[inline(always)]
    pub fn town(&self) -> Option<[u8; 8]> {
        if (self.presence_mask & Self::MASK_TOWN) != 0 {
            Some(self.town)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_town(&mut self, town: Option<[u8; 8]>) {
        match town {
            Some(value) => {
                self.town = value;
                self.presence_mask |= Self::MASK_TOWN;
            }
            None => {
                self.town = [0; 8];
                self.presence_mask &= !Self::MASK_TOWN;
            }
        }
    }

    #[inline(always)]
    pub fn postcode(&self) -> Option<[u8; 8]> {
        if (self.presence_mask & Self::MASK_POSTCODE) != 0 {
            Some(self.postcode)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_postcode(&mut self, postcode: Option<[u8; 8]>) {
        match postcode {
            Some(value) => {
                self.postcode = value;
                self.presence_mask |= Self::MASK_POSTCODE;
            }
            None => {
                self.postcode = [0; 8];
                self.presence_mask &= !Self::MASK_POSTCODE;
            }
        }
    }

    #[inline(always)]
    pub fn country(&self) -> Option<[u8; 2]> {
        if (self.presence_mask & Self::MASK_COUNTRY) != 0 {
            Some(self.country)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_country(&mut self, country: Option<[u8; 2]>) {
        match country {
            Some(value) => {
                self.country = value;
                self.presence_mask |= Self::MASK_COUNTRY;
            }
            None => {
                self.country = [0; 2];
                self.presence_mask &= !Self::MASK_COUNTRY;
            }
        }
    }

    #[inline(always)]
    pub fn username(&self) -> Option<[u8; 16]> {
        if (self.presence_mask & Self::MASK_USERNAME) != 0 {
            Some(self.username)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_username(&mut self, username: Option<[u8; 16]>) {
        match username {
            Some(value) => {
                self.username = value;
                self.presence_mask |= Self::MASK_USERNAME;
            }
            None => {
                self.username = [0; 16];
                self.presence_mask &= !Self::MASK_USERNAME;
            }
        }
    }

    #[inline(always)]
    pub fn password(&self) -> Option<[u8; 32]> {
        if (self.presence_mask & Self::MASK_PASSWORD) != 0 {
            Some(self.password)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_password(&mut self, password: Option<[u8; 32]>) {
        match password {
            Some(value) => {
                self.password = value;
                self.presence_mask |= Self::MASK_PASSWORD;
            }
            None => {
                self.password = [0; 32];
                self.presence_mask &= !Self::MASK_PASSWORD;
            }
        }
    }

    #[inline(always)]
    pub fn date_of_birth(&self) -> Option<i32> {
        if (self.presence_mask & Self::MASK_DATE_OF_BIRTH) != 0 {
            Some(self.date_of_birth)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_date_of_birth(&mut self, date_of_birth: Option<i32>) {
        match date_of_birth {
            Some(value) => {
                self.date_of_birth = value;
                self.presence_mask |= Self::MASK_DATE_OF_BIRTH;
            }
            None => {
                self.date_of_birth = 0;
                self.presence_mask &= !Self::MASK_DATE_OF_BIRTH;
            }
        }
    }

    #[inline(always)]
    pub fn company_id(&self) -> Option<u64> {
        if (self.presence_mask & Self::MASK_COMPANY_ID) != 0 {
            Some(self.company_id)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_company_id(&mut self, company_id: Option<u64>) {
        match company_id {
            Some(value) => {
                self.company_id = value;
                self.presence_mask |= Self::MASK_COMPANY_ID;
            }
            None => {
                self.company_id = 0;
                self.presence_mask &= !Self::MASK_COMPANY_ID;
            }
        }
    }

    #[inline(always)]
    pub fn distinct_staff_per_day(&self) -> Option<i32> {
        if (self.presence_mask & Self::MASK_DISTINCT_STAFF_PER_DAY) != 0 {
            Some(self.distinct_staff_per_day)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_distinct_staff_per_day(&mut self, distinct_staff_per_day: Option<i32>) {
        match distinct_staff_per_day {
            Some(value) => {
                self.distinct_staff_per_day = value;
                self.presence_mask |= Self::MASK_DISTINCT_STAFF_PER_DAY;
            }
            None => {
                self.distinct_staff_per_day = 0;
                self.presence_mask &= !Self::MASK_DISTINCT_STAFF_PER_DAY;
            }
        }
    }

    #[inline(always)]
    pub fn staff_call_per_day(&self) -> Option<i32> {
        if (self.presence_mask & Self::MASK_STAFF_CALL_PER_DAY) != 0 {
            Some(self.staff_call_per_day)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_staff_call_per_day(&mut self, staff_call_per_day: Option<i32>) {
        match staff_call_per_day {
            Some(value) => {
                self.staff_call_per_day = value;
                self.presence_mask |= Self::MASK_STAFF_CALL_PER_DAY;
            }
            None => {
                self.staff_call_per_day = 0;
                self.presence_mask &= !Self::MASK_STAFF_CALL_PER_DAY;
            }
        }
    }

    #[inline(always)]
    pub fn break_mins(&self) -> Option<i32> {
        if (self.presence_mask & Self::MASK_BREAK_MINS) != 0 {
            Some(self.break_mins)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_break_mins(&mut self, break_mins: Option<i32>) {
        match break_mins {
            Some(value) => {
                self.break_mins = value;
                self.presence_mask |= Self::MASK_BREAK_MINS;
            }
            None => {
                self.break_mins = 0;
                self.presence_mask &= !Self::MASK_BREAK_MINS;
            }
        }
    }

    #[inline(always)]
    pub fn break_required_after_mins(&self) -> Option<i32> {
        if (self.presence_mask & Self::MASK_BREAK_REQUIRED_AFTER_MINS) != 0 {
            Some(self.break_required_after_mins)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_break_required_after_mins(&mut self, break_required_after_mins: Option<i32>) {
        match break_required_after_mins {
            Some(value) => {
                self.break_required_after_mins = value;
                self.presence_mask |= Self::MASK_BREAK_REQUIRED_AFTER_MINS;
            }
            None => {
                self.break_required_after_mins = 0;
                self.presence_mask &= !Self::MASK_BREAK_REQUIRED_AFTER_MINS;
            }
        }
    }

    #[inline(always)]
    pub fn gender(&self) -> Option<u8> {
        if (self.presence_mask & Self::MASK_GENDER) != 0 {
            Some(self.gender)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_gender(&mut self, gender: Option<u8>) {
        match gender {
            Some(value) => {
                self.gender = value;
                self.presence_mask |= Self::MASK_GENDER;
            }
            None => {
                self.gender = 0;
                self.presence_mask &= !Self::MASK_GENDER;
            }
        }
    }

    #[inline(always)]
    pub fn transport(&self) -> Option<u8> {
        if (self.presence_mask & Self::MASK_TRANSPORT) != 0 {
            Some(self.transport)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_transport(&mut self, transport: Option<u8>) {
        match transport {
            Some(value) => {
                self.transport = value;
                self.presence_mask |= Self::MASK_TRANSPORT;
            }
            None => {
                self.transport = 0;
                self.presence_mask &= !Self::MASK_TRANSPORT;
            }
        }
    }
}

pub const KIND_USER_LIST_USER: u8 = 13;
