use crate::db_service::DbService;
use crate::id_service::IdService;

use crate::user::create_service_user::UserCreateServiceUser;
use crate::user::{User, UserType};

pub(crate) async fn create_service_user(db_service: &impl DbService, id_service: &mut impl IdService, created_by: i64, company_id: Option<i64>, body: UserCreateServiceUser) -> Result<Option<User>, Box<dyn std::error::Error + Send + Sync>> {
    let id = id_service.next_id().await?;
    let now = chrono::Utc::now();
    let user = db_service
        .create_with_id::<User>(serde_json::json!({
            "id": id,
            "user_type": UserType::ServiceUser,
            "first_name": body.first_name,
            "last_name": body.last_name,
            "date_of_birth": null,
            "address_line1": null,
            "address_line2": null,
            "town": null,
            "postcode": null,
            "country": null,
            "company_id": company_id,
            "monday_morning": false,
            "monday_lunch": false,
            "monday_tea": false,
            "monday_evening": false,
            "monday_night": false,
            "tuesday_morning": false,
            "tuesday_lunch": false,
            "tuesday_tea": false,
            "tuesday_evening": false,
            "tuesday_night": false,
            "wednesday_morning": false,
            "wednesday_lunch": false,
            "wednesday_tea": false,
            "wednesday_evening": false,
            "wednesday_night": false,
            "thursday_morning": false,
            "thursday_lunch": false,
            "thursday_tea": false,
            "thursday_evening": false,
            "thursday_night": false,
            "friday_morning": false,
            "friday_lunch": false,
            "friday_tea": false,
            "friday_evening": false,
            "friday_night": false,
            "saturday_morning": false,
            "saturday_lunch": false,
            "saturday_tea": false,
            "saturday_evening": false,
            "saturday_night": false,
            "sunday_morning": false,
            "sunday_lunch": false,
            "sunday_tea": false,
            "sunday_evening": false,
            "sunday_night": false,
            "distinct_staff_per_day": null,
            "staff_call_per_day": null,
            "break_mins": null,
            "break_required_after_mins": null,
            "gender": null,
            "transport": null,
            "reason": "service user created",
            "created_by": created_by,
            "updated_by": created_by,
            "created_at": now,
            "updated_at": now,
            "username": uuid::Uuid::new_v4().to_string(),
            "password": uuid::Uuid::new_v4().to_string(),
            "matrix_id": null,
        }))
        .await?;
    id_service.commit_id().await?;
    Ok(Some(user))
}
