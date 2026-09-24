pub mod handle;
pub mod route;

use crate::care::list_shift::CareListShift;
use crate::user::list_user::UserListUser;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CareGetMyRota {
    pub service_user: UserListUser,
    pub parent: UserListUser,
    pub staffs: [UserListUser; 2],
    pub shift: CareListShift,
}
