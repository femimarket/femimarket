use super::*;
pub async fn command(
    db_service: &(impl DbService + IdService),
    files: &[std::path::PathBuf],
    postcode: &str,
    lat: &str,
    long: &str,
    country: [u8; 2],
) -> Result<(), &'static str> {
    let mut written = 0;
    let mut skipped = 0;
    for file in files {
        let mut reader = csv::Reader::from_path(file)
            .map_err(|error| {
                tracing::error!(path = % file.display(), % error, "postcode file");
                "a postcode file could not be opened"
            })?;
        let headers = reader
            .headers()
            .map_err(|error| {
                tracing::error!(path = % file.display(), % error, "postcode file");
                "a postcode file has no header line"
            })?;
        let column = |name: &str| {
            headers
                .iter()
                .position(|header| header == name)
                .ok_or_else(|| {
                    tracing::error!(
                        path = % file.display(), field = name, "postcode file"
                    );
                    "a postcode file has no such field"
                })
        };
        let (postcode_index, lat_index, long_index) = (
            column(postcode)?,
            column(lat)?,
            column(long)?,
        );
        for record in reader.records() {
            let record = record
                .map_err(|error| {
                    tracing::error!(path = % file.display(), % error, "postcode file");
                    "a postcode file row could not be read"
                })?;
            let latitude: f64 = record[lat_index]
                .parse()
                .map_err(|error| {
                    tracing::error!(
                        path = % file.display(), field = lat, value = &
                        record[lat_index], % error, "postcode file"
                    );
                    "a latitude is not a number"
                })?;
            let longitude: f64 = record[long_index]
                .parse()
                .map_err(|error| {
                    tracing::error!(
                        path = % file.display(), field = long, value = &
                        record[long_index], % error, "postcode file"
                    );
                    "a longitude is not a number"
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
                .ok_or_else(|| {
                    tracing::error!(
                        path = % file.display(), field = postcode, value = % key,
                        "postcode file"
                    );
                    "a postcode is longer than 10 bytes"
                })?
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
                .map_err(|error| {
                    tracing::error!(path = % file.display(), error, "postcode file");
                    "a postcode could not be written"
                })?;
            next_id.commit();
            written += 1;
        }
    }
    println!("{written} postcodes written, {skipped} rows without a coordinate skipped");
    Ok(())
}
