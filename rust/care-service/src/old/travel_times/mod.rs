use mysql_async::prelude::FromRow;

#[derive(Clone, Debug, PartialEq, Eq, FromRow, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
#[mysql(crate_name = "mysql_async", table_name = "travel_times")]
pub struct TravelTime {
    pub id: i32,
    pub from_postcode_id: String,
    pub to_postcode_id: String,
    pub transport_mode_id: String,
    pub travel_mins: i32,
    pub departure_time: Option<chrono::NaiveDateTime>,
}
