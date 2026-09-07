pub async fn csv(
    database_url: &str,
    files: &[std::path::PathBuf],
    postcode: &str,
    lat: &str,
    long: &str,
    country: crate::country::Country,
) -> Result<(), Box<dyn std::error::Error>> {
    let (client, connection) = tokio_postgres::connect(database_url, tokio_postgres::NoTls).await?;
    tokio::spawn(connection);
    let statement = client.prepare(include_str!("csv.sql")).await?;
    let country = country.to_string();
    let mut written = 0;
    let mut skipped = 0;
    let mut postcodes = Vec::new();
    let mut longs = Vec::new();
    let mut lats = Vec::new();
    for file in files {
        let mut reader = csv::Reader::from_path(file)?;
        let headers = reader.headers()?.clone();
        let postcode_index = headers.iter().position(|header| header == postcode).ok_or(format!("{}: no field {postcode}", file.display()))?;
        let lat_index = headers.iter().position(|header| header == lat).ok_or(format!("{}: no field {lat}", file.display()))?;
        let long_index = headers.iter().position(|header| header == long).ok_or(format!("{}: no field {long}", file.display()))?;
        for record in reader.records() {
            let record = record?;
            let latitude: f64 = record[lat_index].parse().map_err(|error| format!("{}: {lat} {:?}: {error}", file.display(), &record[lat_index]))?;
            let longitude: f64 = record[long_index].parse().map_err(|error| format!("{}: {long} {:?}: {error}", file.display(), &record[long_index]))?;
            if !(-90.0..=90.0).contains(&latitude) || !(-180.0..=180.0).contains(&longitude) {
                skipped += 1;
                continue;
            }
            postcodes.push(record[postcode_index].to_string());
            lats.push(latitude);
            longs.push(longitude);
            if postcodes.len() == 10_000 {
                client.execute(&statement, &[&postcodes, &longs, &lats, &country]).await?;
                written += postcodes.len();
                postcodes.clear();
                longs.clear();
                lats.clear();
            }
        }
    }
    if !postcodes.is_empty() {
        client.execute(&statement, &[&postcodes, &longs, &lats, &country]).await?;
        written += postcodes.len();
    }
    println!("{written} postcodes written, {skipped} rows without a coordinate skipped");
    Ok(())
}
