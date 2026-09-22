use crate::care::shifts::Shift;
use crate::care::whitelists::Whitelist;
use crate::db_service::DbService;

pub(crate) async fn get_whitelists(db_service: &impl DbService, company_id: i64) -> Result<Vec<Whitelist>, Box<dyn std::error::Error + Send + Sync>> {
    let shifts = db_service.filter1::<Shift, i64>("company_id", company_id).await?;
    Ok(db_service
        .limit1000::<Whitelist>()
        .await?
        .into_iter()
        .filter(|whitelist| shifts.iter().any(|shift| shift.id == whitelist.shift_id))
        .collect())
}
