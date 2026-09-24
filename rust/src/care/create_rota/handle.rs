use crate::db_service::DbService;
use crate::id_service::IdService;

use crate::care::create_rota::CareCreateRota;
use crate::care::rota::Rota;

pub(crate) async fn create_rota(
    db_service: &(impl DbService + IdService),
    user_id: u64,
    body: CareCreateRota,
) -> Result<Option<Rota>, Box<dyn std::error::Error + Send + Sync>> {
    let next_id = db_service.next_id().await;
    let mut rota: Rota = unsafe { std::mem::zeroed() };
    rota.id = next_id.id();
    rota.note = body.note;
    rota.user_id = user_id;
    rota.created_at = chrono::Utc::now().timestamp();
    db_service.create_with_id(unsafe { std::slice::from_raw_parts((&rota as *const Rota) as *const u8, std::mem::size_of::<Rota>()) }).await.map_err(|error| format!("{error:?}"))?;
    next_id.commit();
    Ok(Some(rota))
}
