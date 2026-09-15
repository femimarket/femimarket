//! Every person the system knows lives in user-service; this module only
//! re-exports the one user object so care handlers keep their names.

pub mod route;

pub use user_service::users::{Availability, Gender, User, UserType};
