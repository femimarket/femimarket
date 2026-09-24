use crate::db_service::DbService;

use super::ShiftRota;
use crate::care::shifts::Shift;
use crate::user::User;

pub(crate) async fn get_rota(
    user_db_service: &impl DbService,
    shift_db_service: &impl DbService,
) -> Result<Vec<ShiftRota>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found_users =
        unsafe { Box::<[std::mem::MaybeUninit<User>; 1000]>::new_uninit().assume_init() };
    let user_count = user_db_service
        .limit1000(&mut found_users)
        .await
        .map_err(|error| format!("{error:?}"))?;
    let users = found_users[..user_count]
        .iter()
        .map(|user| unsafe { user.assume_init_read() })
        .map(|mut user| {
            user.set_password(None);
            user
        })
        .collect::<Vec<_>>();
    let mut found_shifts =
        unsafe { Box::<[std::mem::MaybeUninit<Shift>; 1000]>::new_uninit().assume_init() };
    let shift_count = shift_db_service
        .limit1000(&mut found_shifts)
        .await
        .map_err(|error| format!("{error:?}"))?;
    Ok(found_shifts[..shift_count]
        .iter()
        .map(|shift| unsafe { shift.assume_init_read() })
        .filter(|shift| shift.status == Shift::STATUS_TRUE)
        .filter_map(|shift| {
            Some(ShiftRota {
                service_user: *users.iter().find(|user| user.id == shift.service_user_id)?,
                parent: *users.iter().find(|user| user.id == shift.company_id)?,
                staffs: [
                    shift
                        .staff1_id()
                        .and_then(|staff_id| users.iter().find(|user| user.id == staff_id).copied())
                        .unwrap_or(unsafe { std::mem::zeroed::<User>() }),
                    shift
                        .staff2_id()
                        .and_then(|staff_id| users.iter().find(|user| user.id == staff_id).copied())
                        .unwrap_or(unsafe { std::mem::zeroed::<User>() }),
                ],
                shift,
            })
        })
        .collect())
}
