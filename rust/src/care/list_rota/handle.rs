use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::care::list_rota::{CareListRota, KIND_CARE_LIST_ROTA};
pub(crate) async fn list_rota(
    db_service: &impl DbService,
    wanted: &CareListRota,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<CareListRota>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            KIND_CARE_LIST_ROTA,
            |care_list_rota: &CareListRota| {
                care_list_rota.passes_filter(wanted, ops)
            },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|care_list_rota| {
            unsafe { care_list_rota.assume_init_mut() }.list_rota()
        });
    Ok(count)
}
pub(crate) async fn post_list_rota(
    db_service: &(impl DbService + IdService),
    body: CareListRota,
) -> Result<CareListRota, &'static str> {
    if body.day_from_280926 != 0 {
        let mut found: [std::mem::MaybeUninit<CareListRota>; 1000] = unsafe {
            std::mem::MaybeUninit::uninit().assume_init()
        };
        let count = db_service
            .filter1000(
                crate::care::list_rota::KIND_CARE_LIST_ROTA,
                |care_list_rota: &CareListRota| {
                    care_list_rota.day_from_280926 == body.day_from_280926
                },
                &mut found,
            )
            .await?;
        if count != 0 {
            return Err("a rota is already published on that day");
        }
    }
    let next_id = db_service.next_id().await;
    let mut care_list_rota = body;
    care_list_rota.id = next_id.id();
    care_list_rota.kind = u16::from(crate::care::list_rota::KIND_CARE_LIST_ROTA);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&care_list_rota as *const CareListRota) as *const u8,
                std::mem::size_of::<CareListRota>(),
            )
        })
        .await?;
    next_id.commit();
    care_list_rota.post_list_rota();
    Ok(care_list_rota)
}
pub(crate) async fn put_list_rota(
    db_service: &impl DbService,
    body: CareListRota,
) -> Result<Option<()>, &'static str> {
    if body.day_from_280926 != 0 {
        let mut found: [std::mem::MaybeUninit<CareListRota>; 1000] = unsafe {
            std::mem::MaybeUninit::uninit().assume_init()
        };
        let count = db_service
            .filter1000(
                crate::care::list_rota::KIND_CARE_LIST_ROTA,
                |care_list_rota: &CareListRota| {
                    care_list_rota.day_from_280926 == body.day_from_280926
                        && care_list_rota.id != body.id
                },
                &mut found,
            )
            .await?;
        if count != 0 {
            return Err("a rota is already published on that day");
        }
    }
    match db_service.id::<CareListRota>(body.id).await? {
        Some(_) => {
            let mut care_list_rota = body;
            care_list_rota.kind = u16::from(crate::care::list_rota::KIND_CARE_LIST_ROTA);
            care_list_rota.put_list_rota();
            db_service
                .update_with_id(
                    care_list_rota.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_rota as *const CareListRota) as *const u8,
                            std::mem::size_of::<CareListRota>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_rota_user_id(
    db_service: &impl DbService,
    id: u64,
    user_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListRota>(id).await? {
        Some(mut care_list_rota) => {
            care_list_rota.user_id = user_id;
            care_list_rota.patch_list_rota_user_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_rota as *const CareListRota) as *const u8,
                            std::mem::size_of::<CareListRota>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_rota_second3(
    db_service: &impl DbService,
    id: u64,
    second3: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListRota>(id).await? {
        Some(mut care_list_rota) => {
            care_list_rota.second3 = second3;
            care_list_rota.patch_list_rota_second3();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_rota as *const CareListRota) as *const u8,
                            std::mem::size_of::<CareListRota>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_rota_day_from_280926(
    db_service: &impl DbService,
    id: u64,
    day_from_280926: u16,
) -> Result<Option<()>, &'static str> {
    if day_from_280926 != 0 {
        let mut found: [std::mem::MaybeUninit<CareListRota>; 1000] = unsafe {
            std::mem::MaybeUninit::uninit().assume_init()
        };
        let count = db_service
            .filter1000(
                crate::care::list_rota::KIND_CARE_LIST_ROTA,
                |care_list_rota: &CareListRota| {
                    care_list_rota.day_from_280926 == day_from_280926
                        && care_list_rota.id != id
                },
                &mut found,
            )
            .await?;
        if count != 0 {
            return Err("a rota is already published on that day");
        }
    }
    match db_service.id::<CareListRota>(id).await? {
        Some(mut care_list_rota) => {
            care_list_rota.day_from_280926 = day_from_280926;
            care_list_rota.patch_list_rota_day_from_280926();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_rota as *const CareListRota) as *const u8,
                            std::mem::size_of::<CareListRota>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
