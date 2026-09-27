use crate::db_service::DbService;
use crate::id_service::IdService;

use crate::geo::list_geo::{GeoListGeo, KIND_GEO_LIST_GEO};

pub(crate) async fn list_geo(db_service: &impl DbService, wanted: &GeoListGeo, ops: u64) -> Result<Vec<GeoListGeo>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<GeoListGeo>; 1000]>::new_uninit().assume_init() };
    let count = db_service
        .filter1000(
            KIND_GEO_LIST_GEO,
            |geo: &GeoListGeo| {
                geo.passes_filter(wanted, ops)
            },
            &mut found,
        )
        .await
        .map_err(|error| format!("{error:?}"))?;
    found[..count].iter_mut().for_each(|geo| unsafe { geo.assume_init_mut() }.list_geo());
    Ok(found[..count].iter().map(|geo| unsafe { geo.assume_init_read() }).collect())
}

pub(crate) async fn post_list_geo(db_service: &(impl DbService + IdService), body: GeoListGeo) -> Result<GeoListGeo, Box<dyn std::error::Error + Send + Sync>> {
    let next_id = db_service.next_id().await;
    let mut geo = body;
    geo.id = next_id.id();
    geo.kind = u16::from(KIND_GEO_LIST_GEO);
    db_service.create_with_id(unsafe { std::slice::from_raw_parts((&geo as *const GeoListGeo) as *const u8, std::mem::size_of::<GeoListGeo>()) }).await.map_err(|error| format!("{error:?}"))?;
    next_id.commit();
    geo.post_list_geo();
    Ok(geo)
}

pub(crate) async fn put_list_geo(db_service: &impl DbService, body: GeoListGeo) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<GeoListGeo>(body.id).await.map_err(|error| format!("{error:?}"))? {
        Some(_) => {
            let mut geo = body;
            geo.kind = u16::from(KIND_GEO_LIST_GEO);
            geo.put_list_geo();
            db_service.update_with_id(geo.id, unsafe { std::slice::from_raw_parts((&geo as *const GeoListGeo) as *const u8, std::mem::size_of::<GeoListGeo>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_geo_lat(db_service: &impl DbService, id: u64, lat: f64) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<GeoListGeo>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut geo) => {
            geo.lat = lat;
            geo.patch_list_geo_lat();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&geo as *const GeoListGeo) as *const u8, std::mem::size_of::<GeoListGeo>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_geo_long(db_service: &impl DbService, id: u64, long: f64) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<GeoListGeo>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut geo) => {
            geo.long = long;
            geo.patch_list_geo_long();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&geo as *const GeoListGeo) as *const u8, std::mem::size_of::<GeoListGeo>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_geo_country(db_service: &impl DbService, id: u64, country: [u8; 2]) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<GeoListGeo>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut geo) => {
            geo.country = country;
            geo.patch_list_geo_country();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&geo as *const GeoListGeo) as *const u8, std::mem::size_of::<GeoListGeo>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_geo_postcode(db_service: &impl DbService, id: u64, postcode: [u8; 10]) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<GeoListGeo>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut geo) => {
            geo.postcode = postcode;
            geo.patch_list_geo_postcode();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&geo as *const GeoListGeo) as *const u8, std::mem::size_of::<GeoListGeo>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
