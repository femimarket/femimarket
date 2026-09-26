use crate::db_service::DbService;
use crate::id_service::IdService;

use crate::care::create_rota::CareCreateRota;
use crate::care::list_rota::{CareListRota, KIND_CARE_LIST_ROTA};

pub(crate) async fn create_rota(
    db_service: &(impl DbService + IdService),
    user_id: u64,
    body: CareCreateRota,
) -> Result<Option<CareListRota>, Box<dyn std::error::Error + Send + Sync>> {
    let next_id = db_service.next_id().await;
    let mut rota: CareListRota = unsafe { std::mem::zeroed() };
    rota.id = next_id.id();
    rota.kind = u16::from(KIND_CARE_LIST_ROTA);
    rota.note = body.note;
    rota.user_id = user_id;
    db_service.create_with_id(unsafe { std::slice::from_raw_parts((&rota as *const CareListRota) as *const u8, std::mem::size_of::<CareListRota>()) }).await.map_err(|error| format!("{error:?}"))?;
    next_id.commit();
    Ok(Some(rota))
}
