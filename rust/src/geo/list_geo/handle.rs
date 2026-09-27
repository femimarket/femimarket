use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::geo::list_geo::{GeoListGeo, KIND_GEO_LIST_GEO};
pub(crate) async fn list_geo(
    db_service: &impl DbService,
    wanted: &GeoListGeo,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<GeoListGeo>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            KIND_GEO_LIST_GEO,
            |geo: &GeoListGeo| { geo.passes_filter(wanted, ops) },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|geo| unsafe { geo.assume_init_mut() }.list_geo());
    Ok(count)
}
pub(crate) async fn post_list_geo(
    db_service: &(impl DbService + IdService),
    body: GeoListGeo,
) -> Result<GeoListGeo, &'static str> {
    let next_id = db_service.next_id().await;
    let mut geo = body;
    geo.id = next_id.id();
    geo.kind = u16::from(KIND_GEO_LIST_GEO);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&geo as *const GeoListGeo) as *const u8,
                std::mem::size_of::<GeoListGeo>(),
            )
        })
        .await?;
    next_id.commit();
    geo.post_list_geo();
    Ok(geo)
}
pub(crate) async fn put_list_geo(
    db_service: &impl DbService,
    body: GeoListGeo,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<GeoListGeo>(body.id).await? {
        Some(_) => {
            let mut geo = body;
            geo.kind = u16::from(KIND_GEO_LIST_GEO);
            geo.put_list_geo();
            db_service
                .update_with_id(
                    geo.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&geo as *const GeoListGeo) as *const u8,
                            std::mem::size_of::<GeoListGeo>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_geo_lat(
    db_service: &impl DbService,
    id: u64,
    lat: f64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<GeoListGeo>(id).await? {
        Some(mut geo) => {
            geo.lat = lat;
            geo.patch_list_geo_lat();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&geo as *const GeoListGeo) as *const u8,
                            std::mem::size_of::<GeoListGeo>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_geo_long(
    db_service: &impl DbService,
    id: u64,
    long: f64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<GeoListGeo>(id).await? {
        Some(mut geo) => {
            geo.long = long;
            geo.patch_list_geo_long();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&geo as *const GeoListGeo) as *const u8,
                            std::mem::size_of::<GeoListGeo>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_geo_country(
    db_service: &impl DbService,
    id: u64,
    country: [u8; 2],
) -> Result<Option<()>, &'static str> {
    match db_service.id::<GeoListGeo>(id).await? {
        Some(mut geo) => {
            geo.country = country;
            geo.patch_list_geo_country();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&geo as *const GeoListGeo) as *const u8,
                            std::mem::size_of::<GeoListGeo>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_geo_postcode(
    db_service: &impl DbService,
    id: u64,
    postcode: [u8; 10],
) -> Result<Option<()>, &'static str> {
    match db_service.id::<GeoListGeo>(id).await? {
        Some(mut geo) => {
            geo.postcode = postcode;
            geo.patch_list_geo_postcode();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&geo as *const GeoListGeo) as *const u8,
                            std::mem::size_of::<GeoListGeo>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
