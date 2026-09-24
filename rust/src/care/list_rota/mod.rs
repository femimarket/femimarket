pub mod handle;
pub mod route;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CareListRota {
    pub id: u64,
    pub kind: u8,
    presence_mask: u64,
    wall_seconds: f64,
    pub note: [u8; 32],
    pub user_id: u64,
    pub created_at: i64,
}

impl CareListRota {
    pub const MASK_WALL_SECONDS: u64 = 1 << 0;

    #[inline(always)]
    pub fn wall_seconds(&self) -> Option<f64> {
        if (self.presence_mask & Self::MASK_WALL_SECONDS) != 0 {
            Some(self.wall_seconds)
        } else {
            None
        }
    }

    #[inline(always)]
    pub fn set_wall_seconds(&mut self, wall_seconds: Option<f64>) {
        match wall_seconds {
            Some(value) => {
                self.wall_seconds = value;
                self.presence_mask |= Self::MASK_WALL_SECONDS;
            }
            None => {
                self.wall_seconds = 0.0;
                self.presence_mask &= !Self::MASK_WALL_SECONDS;
            }
        }
    }
}

pub const KIND_CARE_LIST_ROTA: u8 = 2;
