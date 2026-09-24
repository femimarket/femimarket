use crate::db_service::DbService;

use crate::geo::list_geo::{GeoListGeo, KIND_GEO_LIST_GEO};

pub(crate) async fn get_geo(db_service: &impl DbService, country: [u8; 2], id: [u8; 10]) -> Result<Option<GeoListGeo>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<GeoListGeo>; 1000]>::new_uninit().assume_init() };
    let count = db_service
        .filter1000(KIND_GEO_LIST_GEO, |geo: &GeoListGeo| geo.country == country && geo.postcode == id, &mut found)
        .await
        .map_err(|error| format!("{error:?}"))?;
    Ok(found[..count].first().map(|geo| unsafe { geo.assume_init_read() }))
}
