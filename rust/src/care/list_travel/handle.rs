use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::care::list_travel::{CareListTravel, KIND_CARE_LIST_TRAVEL};
pub(crate) async fn list_travel(
    db_service: &impl DbService,
    wanted: &CareListTravel,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<CareListTravel>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            KIND_CARE_LIST_TRAVEL,
            |care_list_travel: &CareListTravel| {
                care_list_travel.passes_filter(wanted, ops)
            },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|care_list_travel| {
            unsafe { care_list_travel.assume_init_mut() }.list_travel()
        });
    Ok(count)
}
pub(crate) async fn post_list_travel(
    db_service: &(impl DbService + IdService),
    body: CareListTravel,
) -> Result<CareListTravel, &'static str> {
    let next_id = db_service.next_id().await;
    let mut care_list_travel = body;
    care_list_travel.id = next_id.id();
    care_list_travel.kind = u16::from(KIND_CARE_LIST_TRAVEL);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&care_list_travel as *const CareListTravel) as *const u8,
                std::mem::size_of::<CareListTravel>(),
            )
        })
        .await?;
    next_id.commit();
    care_list_travel.post_list_travel();
    Ok(care_list_travel)
}
pub(crate) async fn put_list_travel(
    db_service: &impl DbService,
    body: CareListTravel,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListTravel>(body.id).await? {
        Some(_) => {
            let mut care_list_travel = body;
            care_list_travel.kind = u16::from(KIND_CARE_LIST_TRAVEL);
            care_list_travel.put_list_travel();
            db_service
                .update_with_id(
                    care_list_travel.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_travel as *const CareListTravel) as *const u8,
                            std::mem::size_of::<CareListTravel>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_travel_from_user_id(
    db_service: &impl DbService,
    id: u64,
    from_user_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListTravel>(id).await? {
        Some(mut care_list_travel) => {
            care_list_travel.from_user_id = from_user_id;
            care_list_travel.patch_list_travel_from_user_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_travel as *const CareListTravel) as *const u8,
                            std::mem::size_of::<CareListTravel>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_travel_to_user_id(
    db_service: &impl DbService,
    id: u64,
    to_user_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListTravel>(id).await? {
        Some(mut care_list_travel) => {
            care_list_travel.to_user_id = to_user_id;
            care_list_travel.patch_list_travel_to_user_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_travel as *const CareListTravel) as *const u8,
                            std::mem::size_of::<CareListTravel>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_travel_car(
    db_service: &impl DbService,
    id: u64,
    car: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListTravel>(id).await? {
        Some(mut care_list_travel) => {
            care_list_travel.car = car;
            care_list_travel.patch_list_travel_car();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_travel as *const CareListTravel) as *const u8,
                            std::mem::size_of::<CareListTravel>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_travel_bike(
    db_service: &impl DbService,
    id: u64,
    bike: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListTravel>(id).await? {
        Some(mut care_list_travel) => {
            care_list_travel.bike = bike;
            care_list_travel.patch_list_travel_bike();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_travel as *const CareListTravel) as *const u8,
                            std::mem::size_of::<CareListTravel>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_travel_walk(
    db_service: &impl DbService,
    id: u64,
    walk: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListTravel>(id).await? {
        Some(mut care_list_travel) => {
            care_list_travel.walk = walk;
            care_list_travel.patch_list_travel_walk();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_travel as *const CareListTravel) as *const u8,
                            std::mem::size_of::<CareListTravel>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_travel_transit(
    db_service: &impl DbService,
    id: u64,
    transit: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListTravel>(id).await? {
        Some(mut care_list_travel) => {
            care_list_travel.transit = transit;
            care_list_travel.patch_list_travel_transit();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_travel as *const CareListTravel) as *const u8,
                            std::mem::size_of::<CareListTravel>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
