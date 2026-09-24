//! One row per solve run: the date it solved, how long it took, and the
//! note - which records how the run ended (optimal, timed-out draft,
//! infeasible) and anything else worth saying about it - the frame around
//! a set of assignments.

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Rota {
    pub id: u64,
    presence_mask: u64,
    /// Wall-clock seconds the solve took.
    wall_seconds: f64,
    pub note: [u8; 32],
    /// Who asserted this fact, and when.
    pub user_id: u64,
    pub created_at: i64,
}

impl Rota {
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
