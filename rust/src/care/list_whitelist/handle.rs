use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::care::list_whitelist::{CareListWhitelist, KIND_CARE_LIST_WHITELIST};
pub(crate) async fn list_whitelist(
    db_service: &impl DbService,
    wanted: &CareListWhitelist,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<CareListWhitelist>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            KIND_CARE_LIST_WHITELIST,
            |care_list_whitelist: &CareListWhitelist| {
                care_list_whitelist.passes_filter(wanted, ops)
            },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|care_list_whitelist| {
            unsafe { care_list_whitelist.assume_init_mut() }.list_whitelist()
        });
    Ok(count)
}
pub(crate) async fn post_list_whitelist(
    db_service: &(impl DbService + IdService),
    body: CareListWhitelist,
) -> Result<CareListWhitelist, &'static str> {
    let next_id = db_service.next_id().await;
    let mut care_list_whitelist = body;
    care_list_whitelist.id = next_id.id();
    care_list_whitelist.kind = u16::from(KIND_CARE_LIST_WHITELIST);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&care_list_whitelist as *const CareListWhitelist) as *const u8,
                std::mem::size_of::<CareListWhitelist>(),
            )
        })
        .await?;
    next_id.commit();
    care_list_whitelist.post_list_whitelist();
    Ok(care_list_whitelist)
}
pub(crate) async fn put_list_whitelist(
    db_service: &impl DbService,
    body: CareListWhitelist,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListWhitelist>(body.id).await? {
        Some(_) => {
            let mut care_list_whitelist = body;
            care_list_whitelist.kind = u16::from(KIND_CARE_LIST_WHITELIST);
            care_list_whitelist.put_list_whitelist();
            db_service
                .update_with_id(
                    care_list_whitelist.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_whitelist as *const CareListWhitelist)
                                as *const u8,
                            std::mem::size_of::<CareListWhitelist>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_whitelist_staff_id(
    db_service: &impl DbService,
    id: u64,
    staff_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListWhitelist>(id).await? {
        Some(mut care_list_whitelist) => {
            care_list_whitelist.staff_id = staff_id;
            care_list_whitelist.patch_list_whitelist_staff_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_whitelist as *const CareListWhitelist)
                                as *const u8,
                            std::mem::size_of::<CareListWhitelist>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_whitelist_b_id(
    db_service: &impl DbService,
    id: u64,
    b_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListWhitelist>(id).await? {
        Some(mut care_list_whitelist) => {
            care_list_whitelist.b_id = b_id;
            care_list_whitelist.patch_list_whitelist_b_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_whitelist as *const CareListWhitelist)
                                as *const u8,
                            std::mem::size_of::<CareListWhitelist>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_whitelist_b_kind(
    db_service: &impl DbService,
    id: u64,
    b_kind: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListWhitelist>(id).await? {
        Some(mut care_list_whitelist) => {
            care_list_whitelist.b_kind = b_kind;
            care_list_whitelist.patch_list_whitelist_b_kind();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_whitelist as *const CareListWhitelist)
                                as *const u8,
                            std::mem::size_of::<CareListWhitelist>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
