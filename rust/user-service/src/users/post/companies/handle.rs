use db_service::DbService;
use db_service::surreal::SurrealDbService;
use id_service::IdService;
use id_service::surreal::SurrealIdService;

use crate::users::post::companies::UserPostCompany;
use crate::users::{User, UserType};

pub(crate) async fn companies(
    db: &surrealdb::Surreal<surrealdb::engine::any::Any>,
    db_service: &SurrealDbService,
    lock: std::sync::Arc<tokio::sync::Mutex<()>>,
    created_by: i64,
    body: UserPostCompany,
) -> Result<Option<User>, Box<dyn std::error::Error + Send + Sync>> {
    let mut id_service = SurrealIdService::new(db.clone(), lock);
    let id = id_service.next_id("users").await?;
    let now = chrono::Utc::now();
    let user = db_service
        .create_with_id("users", User {
            id,
            user_type: UserType::Company,
            first_name: Some(body.first_name),
            last_name: None,
            date_of_birth: None,
            address_line1: None,
            address_line2: None,
            town: None,
            postcode: None,
            country: None,
            company_id: None,
            monday_morning: false,
            monday_lunch: false,
            monday_tea: false,
            monday_evening: false,
            monday_night: false,
            tuesday_morning: false,
            tuesday_lunch: false,
            tuesday_tea: false,
            tuesday_evening: false,
            tuesday_night: false,
            wednesday_morning: false,
            wednesday_lunch: false,
            wednesday_tea: false,
            wednesday_evening: false,
            wednesday_night: false,
            thursday_morning: false,
            thursday_lunch: false,
            thursday_tea: false,
            thursday_evening: false,
            thursday_night: false,
            friday_morning: false,
            friday_lunch: false,
            friday_tea: false,
            friday_evening: false,
            friday_night: false,
            saturday_morning: false,
            saturday_lunch: false,
            saturday_tea: false,
            saturday_evening: false,
            saturday_night: false,
            sunday_morning: false,
            sunday_lunch: false,
            sunday_tea: false,
            sunday_evening: false,
            sunday_night: false,
            distinct_staff_per_day: None,
            staff_call_per_day: None,
            break_mins: None,
            break_required_after_mins: None,
            gender: None,
            transport: None,
            reason: body.reason,
            created_by,
            updated_by: created_by,
            created_at: now,
            updated_at: now,
            username: Some(uuid::Uuid::new_v4().to_string()),
            password: Some(uuid::Uuid::new_v4().to_string()),
            matrix_id: None,
        })
        .await?;
    id_service.commit_id().await?;
    Ok(Some(user))
}
