use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::care::list_weight::{CareListWeight, KIND_CARE_LIST_WEIGHT};
pub(crate) async fn list_weight(
    db_service: &impl DbService,
    wanted: &CareListWeight,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<CareListWeight>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            KIND_CARE_LIST_WEIGHT,
            |weight: &CareListWeight| { weight.passes_filter(wanted, ops) },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|weight| unsafe { weight.assume_init_mut() }.list_weight());
    Ok(count)
}
pub(crate) async fn post_list_weight(
    db_service: &(impl DbService + IdService),
    body: CareListWeight,
) -> Result<CareListWeight, &'static str> {
    let next_id = db_service.next_id().await;
    let mut weight = body;
    weight.id = next_id.id();
    weight.kind = u16::from(KIND_CARE_LIST_WEIGHT);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&weight as *const CareListWeight) as *const u8,
                std::mem::size_of::<CareListWeight>(),
            )
        })
        .await?;
    next_id.commit();
    weight.post_list_weight();
    Ok(weight)
}
pub(crate) async fn put_list_weight(
    db_service: &impl DbService,
    body: CareListWeight,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListWeight>(body.id).await? {
        Some(_) => {
            let mut weight = body;
            weight.kind = u16::from(KIND_CARE_LIST_WEIGHT);
            weight.put_list_weight();
            db_service
                .update_with_id(
                    weight.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&weight as *const CareListWeight) as *const u8,
                            std::mem::size_of::<CareListWeight>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_weight_weight_penalty_uncovered_high_priority_multiplier(
    db_service: &impl DbService,
    id: u64,
    weight_penalty_uncovered_high_priority_multiplier: f64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListWeight>(id).await? {
        Some(mut weight) => {
            weight.weight_penalty_uncovered_high_priority_multiplier = weight_penalty_uncovered_high_priority_multiplier;
            weight.patch_list_weight_weight_penalty_uncovered_high_priority_multiplier();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&weight as *const CareListWeight) as *const u8,
                            std::mem::size_of::<CareListWeight>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_weight_weight_min_same_client_gap_mins(
    db_service: &impl DbService,
    id: u64,
    weight_min_same_client_gap_mins: i32,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListWeight>(id).await? {
        Some(mut weight) => {
            weight.weight_min_same_client_gap_mins = weight_min_same_client_gap_mins;
            weight.patch_list_weight_weight_min_same_client_gap_mins();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&weight as *const CareListWeight) as *const u8,
                            std::mem::size_of::<CareListWeight>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_weight_weight_penalty_non_preferred_worker(
    db_service: &impl DbService,
    id: u64,
    weight_penalty_non_preferred_worker: i32,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListWeight>(id).await? {
        Some(mut weight) => {
            weight.weight_penalty_non_preferred_worker = weight_penalty_non_preferred_worker;
            weight.patch_list_weight_weight_penalty_non_preferred_worker();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&weight as *const CareListWeight) as *const u8,
                            std::mem::size_of::<CareListWeight>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_weight_weight_penalty_partial_double_up(
    db_service: &impl DbService,
    id: u64,
    weight_penalty_partial_double_up: i32,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListWeight>(id).await? {
        Some(mut weight) => {
            weight.weight_penalty_partial_double_up = weight_penalty_partial_double_up;
            weight.patch_list_weight_weight_penalty_partial_double_up();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&weight as *const CareListWeight) as *const u8,
                            std::mem::size_of::<CareListWeight>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_weight_weight_penalty_per_minute_early_leave(
    db_service: &impl DbService,
    id: u64,
    weight_penalty_per_minute_early_leave: i32,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListWeight>(id).await? {
        Some(mut weight) => {
            weight.weight_penalty_per_minute_early_leave = weight_penalty_per_minute_early_leave;
            weight.patch_list_weight_weight_penalty_per_minute_early_leave();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&weight as *const CareListWeight) as *const u8,
                            std::mem::size_of::<CareListWeight>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_weight_weight_penalty_per_minute_late(
    db_service: &impl DbService,
    id: u64,
    weight_penalty_per_minute_late: i32,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListWeight>(id).await? {
        Some(mut weight) => {
            weight.weight_penalty_per_minute_late = weight_penalty_per_minute_late;
            weight.patch_list_weight_weight_penalty_per_minute_late();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&weight as *const CareListWeight) as *const u8,
                            std::mem::size_of::<CareListWeight>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_weight_weight_penalty_per_minute_permissioned_stretch(
    db_service: &impl DbService,
    id: u64,
    weight_penalty_per_minute_permissioned_stretch: i32,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListWeight>(id).await? {
        Some(mut weight) => {
            weight.weight_penalty_per_minute_permissioned_stretch = weight_penalty_per_minute_permissioned_stretch;
            weight.patch_list_weight_weight_penalty_per_minute_permissioned_stretch();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&weight as *const CareListWeight) as *const u8,
                            std::mem::size_of::<CareListWeight>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_weight_weight_penalty_per_minute_start_moved(
    db_service: &impl DbService,
    id: u64,
    weight_penalty_per_minute_start_moved: i32,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListWeight>(id).await? {
        Some(mut weight) => {
            weight.weight_penalty_per_minute_start_moved = weight_penalty_per_minute_start_moved;
            weight.patch_list_weight_weight_penalty_per_minute_start_moved();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&weight as *const CareListWeight) as *const u8,
                            std::mem::size_of::<CareListWeight>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_weight_weight_penalty_per_minute_travel(
    db_service: &impl DbService,
    id: u64,
    weight_penalty_per_minute_travel: i32,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListWeight>(id).await? {
        Some(mut weight) => {
            weight.weight_penalty_per_minute_travel = weight_penalty_per_minute_travel;
            weight.patch_list_weight_weight_penalty_per_minute_travel();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&weight as *const CareListWeight) as *const u8,
                            std::mem::size_of::<CareListWeight>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_weight_weight_penalty_per_taxi_journey(
    db_service: &impl DbService,
    id: u64,
    weight_penalty_per_taxi_journey: i32,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListWeight>(id).await? {
        Some(mut weight) => {
            weight.weight_penalty_per_taxi_journey = weight_penalty_per_taxi_journey;
            weight.patch_list_weight_weight_penalty_per_taxi_journey();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&weight as *const CareListWeight) as *const u8,
                            std::mem::size_of::<CareListWeight>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_weight_weight_penalty_uncovered_visit(
    db_service: &impl DbService,
    id: u64,
    weight_penalty_uncovered_visit: i32,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListWeight>(id).await? {
        Some(mut weight) => {
            weight.weight_penalty_uncovered_visit = weight_penalty_uncovered_visit;
            weight.patch_list_weight_weight_penalty_uncovered_visit();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&weight as *const CareListWeight) as *const u8,
                            std::mem::size_of::<CareListWeight>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
