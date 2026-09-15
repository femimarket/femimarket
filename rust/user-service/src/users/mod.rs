//! Every person the system knows - usertype says which kind:
//! ServiceUser or CareWorker.

pub mod get;
pub mod post;
pub mod put;
pub mod route;

use mysql_async::prelude::{FromRow, FromValue};

#[derive(Clone, Debug, PartialEq, Eq, FromValue, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
#[mysql(crate_name = "mysql_async", is_string)]
pub enum UserType {
    ServiceUser,
    Staff,
    Candidate,
    Management,
    Company,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, FromValue, serde::Serialize, serde::Deserialize, utoipa::ToSchema, clap::ValueEnum)]
#[mysql(crate_name = "mysql_async", is_string)]
pub enum Availability {
    MondayMorning,
    MondayLunch,
    MondayTea,
    MondayEvening,
    MondayNight,
    TuesdayMorning,
    TuesdayLunch,
    TuesdayTea,
    TuesdayEvening,
    TuesdayNight,
    WednesdayMorning,
    WednesdayLunch,
    WednesdayTea,
    WednesdayEvening,
    WednesdayNight,
    ThursdayMorning,
    ThursdayLunch,
    ThursdayTea,
    ThursdayEvening,
    ThursdayNight,
    FridayMorning,
    FridayLunch,
    FridayTea,
    FridayEvening,
    FridayNight,
    SaturdayMorning,
    SaturdayLunch,
    SaturdayTea,
    SaturdayEvening,
    SaturdayNight,
    SundayMorning,
    SundayLunch,
    SundayTea,
    SundayEvening,
    SundayNight,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, FromValue, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
#[mysql(crate_name = "mysql_async", is_string)]
pub enum Gender {
    Female,
    Male,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, FromValue, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
#[mysql(crate_name = "mysql_async", is_string)]
pub enum Transport {
    Public,
    Car1,
    Scooter0,
    Bike0,
}

#[derive(Clone, Debug, PartialEq, Eq, FromRow, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
#[mysql(crate_name = "mysql_async", table_name = "users")]
pub struct User {
    pub id: String,
    pub user_type: UserType,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub date_of_birth: Option<chrono::NaiveDate>,
    pub address_line1: Option<String>,
    pub address_line2: Option<String>,
    pub town: Option<String>,
    pub postcode: Option<String>,
    pub country: Option<String>,
    pub company_id: Option<String>,
    pub monday_morning: bool,
    pub monday_lunch: bool,
    pub monday_tea: bool,
    pub monday_evening: bool,
    pub monday_night: bool,
    pub tuesday_morning: bool,
    pub tuesday_lunch: bool,
    pub tuesday_tea: bool,
    pub tuesday_evening: bool,
    pub tuesday_night: bool,
    pub wednesday_morning: bool,
    pub wednesday_lunch: bool,
    pub wednesday_tea: bool,
    pub wednesday_evening: bool,
    pub wednesday_night: bool,
    pub thursday_morning: bool,
    pub thursday_lunch: bool,
    pub thursday_tea: bool,
    pub thursday_evening: bool,
    pub thursday_night: bool,
    pub friday_morning: bool,
    pub friday_lunch: bool,
    pub friday_tea: bool,
    pub friday_evening: bool,
    pub friday_night: bool,
    pub saturday_morning: bool,
    pub saturday_lunch: bool,
    pub saturday_tea: bool,
    pub saturday_evening: bool,
    pub saturday_night: bool,
    pub sunday_morning: bool,
    pub sunday_lunch: bool,
    pub sunday_tea: bool,
    pub sunday_evening: bool,
    pub sunday_night: bool,
    pub distinct_staff_per_day: Option<i32>,
    pub staff_call_per_day: Option<i32>,
    pub break_mins: Option<i32>,
    pub break_required_after_mins: Option<i32>,
    pub gender: Option<Gender>,
    pub transport: Option<Transport>,
    pub reason: String,
    pub created_by: String,
    pub updated_by: String,
    pub created_at: chrono::NaiveDateTime,
    pub updated_at: chrono::NaiveDateTime,
    pub username: Option<String>,
    pub password: Option<String>,
    pub matrix_id: Option<String>,
}
