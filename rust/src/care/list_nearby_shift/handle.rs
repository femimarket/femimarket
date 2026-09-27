use crate::db_service::DbService;
pub(crate) async fn list_nearby_shift(
    db_service: &impl crate::db_service::DbService,
    travel_url: &str,
    postcode: &str,
    min: i32,
    max: i32,
) -> Result<String, &'static str> {
    Ok("".to_string())
}
