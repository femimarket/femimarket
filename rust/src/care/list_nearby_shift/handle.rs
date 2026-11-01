pub(crate) async fn list_nearby_shift(
    _db_service: &impl crate::db_service::DbService,
    _travel_url: &str,
    _postcode: &str,
    _min: i32,
    _max: i32,
) -> Result<String, &'static str> {
    Ok("".to_string())
}
