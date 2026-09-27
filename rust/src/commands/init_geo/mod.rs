use crate::db_service::DbService;
use crate::geo::list_geo::GeoListGeo;
use crate::id_service::IdService;
use crate::geo::list_geo::KIND_GEO_LIST_GEO;
pub mod command;
pub async fn command(
    db_service: &(impl DbService + IdService),
    files: &[std::path::PathBuf],
    postcode: &str,
    lat: &str,
    long: &str,
    country: [u8; 2],
) -> Result<(), Box<dyn std::error::Error>> {
    let mut written = 0;
    let mut skipped = 0;
    for file in files {
        let mut reader = csv::Reader::from_path(file)?;
        let headers = reader.headers()?.clone();
        let postcode_index = headers
            .iter()
            .position(|header| header == postcode)
            .ok_or(format!("{}: no field {postcode}", file.display()))?;
        let lat_index = headers
            .iter()
            .position(|header| header == lat)
            .ok_or(format!("{}: no field {lat}", file.display()))?;
        let long_index = headers
            .iter()
            .position(|header| header == long)
            .ok_or(format!("{}: no field {long}", file.display()))?;
        for record in reader.records() {
            let record = record?;
            let latitude: f64 = record[lat_index]
                .parse()
                .map_err(|error| {
                    format!(
                        "{}: {lat} {:?}: {error}", file.display(), & record[lat_index]
                    )
                })?;
            let longitude: f64 = record[long_index]
                .parse()
                .map_err(|error| {
                    format!(
                        "{}: {long} {:?}: {error}", file.display(), & record[long_index]
                    )
                })?;
            if !(-90.0..=90.0).contains(&latitude)
                || !(-180.0..=180.0).contains(&longitude)
            {
                skipped += 1;
                continue;
            }
            let key = record[postcode_index]
                .chars()
                .filter(|character| !character.is_whitespace())
                .collect::<String>();
            let mut postcode_bytes = [0u8; 10];
            postcode_bytes
                .get_mut(..key.len())
                .ok_or(
                    format!(
                        "{}: {postcode} {key:?} is longer than 10 bytes", file.display()
                    ),
                )?
                .copy_from_slice(key.as_bytes());
            let next_id = db_service.next_id().await;
            let mut geo: GeoListGeo = unsafe { std::mem::zeroed() };
            geo.id = next_id.id();
            geo.kind = u16::from(KIND_GEO_LIST_GEO);
            geo.lat = latitude;
            geo.long = longitude;
            geo.country = country;
            geo.postcode = postcode_bytes;
            db_service
                .create_with_id(unsafe {
                    std::slice::from_raw_parts(
                        (&geo as *const GeoListGeo) as *const u8,
                        std::mem::size_of::<GeoListGeo>(),
                    )
                })
                .await
                .map_err(|error| format!("{}: {error:?}", file.display()))?;
            next_id.commit();
            written += 1;
        }
    }
    println!("{written} postcodes written, {skipped} rows without a coordinate skipped");
    Ok(())
}
