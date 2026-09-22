use crate::care::bans::Ban;
use crate::db_service::DbService;
use crate::user::User;

pub(crate) async fn get_bans(db_service: &impl DbService, company_id: i64) -> Result<Vec<Ban>, Box<dyn std::error::Error + Send + Sync>> {
    let users = db_service.filter1::<User, i64>("company_id", company_id).await?;
    Ok(db_service
        .limit1000::<Ban>()
        .await?
        .into_iter()
        .filter(|ban| users.iter().any(|user| user.id == ban.staff1_id) && users.iter().any(|user| user.id == ban.staff2_id))
        .collect())
}
