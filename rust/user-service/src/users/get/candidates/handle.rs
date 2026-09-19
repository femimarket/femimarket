use db_service::surreal::SurrealDbService;
use db_service::DbService;

use crate::users::{User, UserType};

pub(crate) async fn candidates(db_service: &SurrealDbService, caller: &User) -> Result<Vec<User>, Box<dyn std::error::Error + Send + Sync>> {
    let management = caller.user_type == UserType::Management;
    Ok(db_service
        .filter2::<User, UserType, Option<i64>>("users", "user_type", UserType::Candidate, "company_id", caller.company_id)
        .await?
        .into_iter()
        .map(|user| match management {
            true => User { password: None, ..user },
            false => User {
                first_name: None,
                last_name: None,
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
