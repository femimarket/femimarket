pub mod graph;
pub mod handle;
pub mod route;

use crate::care::assigned_to::AssignedTo;
use crate::care::shifts::Shift;
use crate::user::User;

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
pub struct CareGetRota {
    pub user: User,
    pub assigned_to: AssignedTo,
    pub shift: Shift,
}
