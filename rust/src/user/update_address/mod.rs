pub mod handle;
pub mod route;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct UserUpdateAddress {
    pub id: u64,
    address_line1: [u8; 32],
    address_line2: [u8; 32],
    town: [u8; 8],
    postcode: [u8; 8],
    country: [u8; 2],
    pub reason: [u8; 32],
}

impl UserUpdateAddress {
    #[inline(always)]
    pub fn address_line1(&self) -> Option<[u8; 32]> {
        if self.address_line1[0] != 0 {
            Some(self.address_line1)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_address_line1(&mut self, address_line1: Option<[u8; 32]>) {
        self.address_line1 = address_line1.unwrap_or([0; 32]);
    }

    #[inline(always)]
    pub fn address_line2(&self) -> Option<[u8; 32]> {
        if self.address_line2[0] != 0 {
            Some(self.address_line2)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_address_line2(&mut self, address_line2: Option<[u8; 32]>) {
        self.address_line2 = address_line2.unwrap_or([0; 32]);
    }

    #[inline(always)]
    pub fn town(&self) -> Option<[u8; 8]> {
        if self.town[0] != 0 {
            Some(self.town)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_town(&mut self, town: Option<[u8; 8]>) {
        self.town = town.unwrap_or([0; 8]);
    }

    #[inline(always)]
    pub fn postcode(&self) -> Option<[u8; 8]> {
        if self.postcode[0] != 0 {
            Some(self.postcode)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_postcode(&mut self, postcode: Option<[u8; 8]>) {
        self.postcode = postcode.unwrap_or([0; 8]);
    }

    #[inline(always)]
    pub fn country(&self) -> Option<[u8; 2]> {
        if self.country[0] != 0 {
            Some(self.country)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_country(&mut self, country: Option<[u8; 2]>) {
        self.country = country.unwrap_or([0; 2]);
    }
}
