use db_service::DbService;

use crate::users::put::address::UserPutAddress;
use crate::users::User;

pub(crate) async fn address(db_service: &impl DbService, id: i64, updated_by: i64, body: UserPutAddress) -> Result<Option<User>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<User>(id).await? {
        Some(stored) => {
            let user = db_service
                .update_with_id(User {
                    address_line1: body.address_line1,
                    address_line2: body.address_line2,
                    town: body.town,
                    postcode: body.postcode,
                    country: body.country,
                    reason: body.reason,
                    updated_by,
                    updated_at: chrono::Utc::now(),
                    ..stored
                })
                .await?;
            Ok(Some(User { password: None, ..user }))
        }
        None => Ok(None),
    }
}
