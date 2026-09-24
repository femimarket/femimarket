pub mod handle;
pub mod route;

use crate::care::shifts::Shift;
use crate::user::User;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct ShiftRota {
    pub service_user: User,
    pub parent: User,
    pub staffs: [User; 2],
    pub shift: Shift,
}
