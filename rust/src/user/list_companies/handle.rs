use crate::db_service::DbService;

use crate::user::{User, UserType};

pub(crate) async fn list_companies(db_service: &impl DbService, caller: &User) -> Result<Vec<User>, Box<dyn std::error::Error + Send + Sync>> {
    let management = caller.user_type == UserType::Management;
    Ok(db_service
        .filter1::<User, UserType>("user_type", UserType::Company)
        .await?
        .into_iter()
        .map(|user| match management {
            true => User { password: None, ..user },
            false => User {
                date_of_birth: None,
                address_line1: None,
                address_line2: None,
                town: None,
                postcode: None,
                country: None,
                password: None,
                ..user
            },
        })
        .collect())
}
