use crate::db_service::DbService;

use crate::geo::list_geo::{GeoListGeo, KIND_GEO_LIST_GEO};

pub(crate) async fn list_geo(db_service: &impl DbService) -> Result<Vec<GeoListGeo>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<GeoListGeo>; 1000]>::new_uninit().assume_init() };
    let count = db_service.limit1000(KIND_GEO_LIST_GEO, &mut found).await.map_err(|error| format!("{error:?}"))?;
    Ok(found[..count].iter().map(|geo| unsafe { geo.assume_init_read() }).collect())
}
