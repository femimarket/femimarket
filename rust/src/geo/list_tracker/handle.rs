use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::geo::list_tracker::{GeoListTracker, KIND_GEO_LIST_TRACKER};
pub(crate) async fn list_tracker(
    db_service: &impl DbService,
    wanted: &GeoListTracker,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<GeoListTracker>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            KIND_GEO_LIST_TRACKER,
            |geo_list_tracker: &GeoListTracker| {
                geo_list_tracker.passes_filter(wanted, ops)
            },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|geo_list_tracker| {
            unsafe { geo_list_tracker.assume_init_mut() }.list_tracker()
        });
    Ok(count)
}
pub(crate) async fn post_list_tracker(
    db_service: &(impl DbService + IdService),
    user_id: u64,
    body: GeoListTracker,
) -> Result<GeoListTracker, &'static str> {
    let next_id = db_service.next_id().await;
    let mut geo_list_tracker = body;
    geo_list_tracker.id = next_id.id();
    geo_list_tracker.kind = u16::from(crate::geo::list_tracker::KIND_GEO_LIST_TRACKER);
    geo_list_tracker.user_id = user_id;
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&geo_list_tracker as *const GeoListTracker) as *const u8,
                std::mem::size_of::<GeoListTracker>(),
            )
        })
        .await?;
    next_id.commit();
    geo_list_tracker.post_list_tracker();
    Ok(geo_list_tracker)
}
pub(crate) async fn put_list_tracker(
    db_service: &impl DbService,
    body: GeoListTracker,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<GeoListTracker>(body.id).await? {
        Some(_) => {
            let mut geo_list_tracker = body;
            geo_list_tracker.kind = u16::from(KIND_GEO_LIST_TRACKER);
            geo_list_tracker.put_list_tracker();
            db_service
                .update_with_id(
                    geo_list_tracker.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&geo_list_tracker as *const GeoListTracker) as *const u8,
                            std::mem::size_of::<GeoListTracker>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_tracker_user_id(
    db_service: &impl DbService,
    id: u64,
    user_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<GeoListTracker>(id).await? {
        Some(mut geo_list_tracker) => {
            geo_list_tracker.user_id = user_id;
            geo_list_tracker.patch_list_tracker_user_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&geo_list_tracker as *const GeoListTracker) as *const u8,
                            std::mem::size_of::<GeoListTracker>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_tracker_lat(
    db_service: &impl DbService,
    id: u64,
    lat: f64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<GeoListTracker>(id).await? {
        Some(mut geo_list_tracker) => {
            geo_list_tracker.lat = lat;
            geo_list_tracker.patch_list_tracker_lat();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&geo_list_tracker as *const GeoListTracker) as *const u8,
                            std::mem::size_of::<GeoListTracker>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_tracker_long(
    db_service: &impl DbService,
    id: u64,
    long: f64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<GeoListTracker>(id).await? {
        Some(mut geo_list_tracker) => {
            geo_list_tracker.long = long;
            geo_list_tracker.patch_list_tracker_long();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&geo_list_tracker as *const GeoListTracker) as *const u8,
                            std::mem::size_of::<GeoListTracker>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_tracker_timestamp(
    db_service: &impl DbService,
    id: u64,
    timestamp: i64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<GeoListTracker>(id).await? {
        Some(mut geo_list_tracker) => {
            geo_list_tracker.timestamp = timestamp;
            geo_list_tracker.patch_list_tracker_timestamp();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&geo_list_tracker as *const GeoListTracker) as *const u8,
                            std::mem::size_of::<GeoListTracker>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
