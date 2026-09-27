use crate::db_service::DbService;
use crate::id_service::IdService;

use crate::care::list_rota::{CareListRota, KIND_CARE_LIST_ROTA};

pub(crate) async fn list_rota(db_service: &impl DbService, wanted: &CareListRota, ops: u64) -> Result<Vec<CareListRota>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<CareListRota>; 1000]>::new_uninit().assume_init() };
    let count = db_service
        .filter1000(
            KIND_CARE_LIST_ROTA,
            |rota: &CareListRota| {
                rota.passes_filter(wanted, ops)
            },
            &mut found,
        )
        .await
        .map_err(|error| format!("{error:?}"))?;
    found[..count].iter_mut().for_each(|rota| unsafe { rota.assume_init_mut() }.list_rota());
    let mut rotas = found[..count].iter().map(|rota| unsafe { rota.assume_init_read() }).collect::<Vec<_>>();
    rotas.sort_by_key(|rota| rota.id);
    Ok(rotas)
}

pub(crate) async fn post_list_rota(db_service: &(impl DbService + IdService), user_id: u64, body: CareListRota) -> Result<CareListRota, Box<dyn std::error::Error + Send + Sync>> {
    let next_id = db_service.next_id().await;
    let mut rota = body;
    rota.id = next_id.id();
    rota.kind = u16::from(KIND_CARE_LIST_ROTA);
    rota.user_id = user_id;
    db_service.create_with_id(unsafe { std::slice::from_raw_parts((&rota as *const CareListRota) as *const u8, std::mem::size_of::<CareListRota>()) }).await.map_err(|error| format!("{error:?}"))?;
    next_id.commit();
    rota.post_list_rota();
    Ok(rota)
}

pub(crate) async fn put_list_rota(db_service: &impl DbService, body: CareListRota) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListRota>(body.id).await.map_err(|error| format!("{error:?}"))? {
        Some(_) => {
            let mut rota = body;
            rota.kind = u16::from(KIND_CARE_LIST_ROTA);
            rota.put_list_rota();
            db_service.update_with_id(rota.id, unsafe { std::slice::from_raw_parts((&rota as *const CareListRota) as *const u8, std::mem::size_of::<CareListRota>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_rota_user_id(db_service: &impl DbService, id: u64, user_id: u64) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListRota>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut rota) => {
            rota.user_id = user_id;
            rota.patch_list_rota_user_id();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&rota as *const CareListRota) as *const u8, std::mem::size_of::<CareListRota>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_rota_second3(db_service: &impl DbService, id: u64, second3: u8) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListRota>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut rota) => {
            rota.second3 = second3;
            rota.patch_list_rota_second3();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&rota as *const CareListRota) as *const u8, std::mem::size_of::<CareListRota>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_rota_note(db_service: &impl DbService, id: u64, note: [u8; 32]) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListRota>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut rota) => {
            rota.note = note;
            rota.patch_list_rota_note();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&rota as *const CareListRota) as *const u8, std::mem::size_of::<CareListRota>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
