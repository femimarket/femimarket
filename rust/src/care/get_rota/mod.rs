pub mod handle;
pub mod route;

use crate::care::assigned_to::AssignedTo;
use crate::care::list_shift::CareListShift;
use crate::user::list_user::UserListUser;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CareGetRota {
    pub user: UserListUser,
    pub assigned_to: AssignedTo,
    pub shift: CareListShift,
}
