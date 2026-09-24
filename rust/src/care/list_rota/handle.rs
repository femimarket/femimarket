use crate::db_service::DbService;

use crate::care::list_rota::{CareListRota, KIND_CARE_LIST_ROTA};

pub(crate) async fn list_rota(db_service: &impl DbService) -> Result<Vec<CareListRota>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<CareListRota>; 1000]>::new_uninit().assume_init() };
    let count = db_service.limit1000(KIND_CARE_LIST_ROTA, &mut found).await.map_err(|error| format!("{error:?}"))?;
    let mut rotas = found[..count].iter().map(|rota| unsafe { rota.assume_init_read() }).collect::<Vec<_>>();
    rotas.sort_by_key(|rota| rota.created_at);
    Ok(rotas)
}
