use crate::db_service::DbService;

use crate::care::shifts::get_rota::ShiftRota;
use crate::care::shifts::Shift;
use crate::user::User;

pub(crate) async fn get_my_rota(user_db_service: &impl DbService, shift_db_service: &impl DbService, user_id: u64) -> Result<Vec<ShiftRota>, Box<dyn std::error::Error + Send + Sync>> {
    let company_id = user_db_service
        .id::<User>(user_id)
        .await
        .map_err(|error| format!("{error:?}"))?
        .and_then(|user| user.company_id())
        .ok_or_else(|| format!("user {user_id} has no company_id"))?;
    let mut found_users = unsafe { Box::<[std::mem::MaybeUninit<User>; 1000]>::new_uninit().assume_init() };
    let user_count = user_db_service
        .filter1000(|user: &User| user.company_id() == Some(company_id), &mut found_users)
        .await
        .map_err(|error| format!("{error:?}"))?;
    let users = found_users[..user_count]
        .iter()
        .map(|user| unsafe { user.assume_init_read() })
        .map(|mut user| {
            user.set_date_of_birth(None);
            user.set_address_line1(None);
            user.set_address_line2(None);
            user.set_town(None);
            user.set_postcode(None);
            user.set_country(None);
            user.set_username(None);
            user.set_password(None);
            user
        })
        .collect::<Vec<_>>();
    let company = user_db_service
        .id::<User>(company_id)
        .await
        .map_err(|error| format!("{error:?}"))?
        .map(|mut user| {
            user.set_date_of_birth(None);
            user.set_address_line1(None);
            user.set_address_line2(None);
            user.set_town(None);
            user.set_postcode(None);
            user.set_country(None);
            user.set_username(None);
            user.set_password(None);
            user
        });
    let mut found_shifts = unsafe { Box::<[std::mem::MaybeUninit<Shift>; 1000]>::new_uninit().assume_init() };
    let shift_count = shift_db_service
        .filter1000(|shift: &Shift| shift.company_id == company_id, &mut found_shifts)
        .await
        .map_err(|error| format!("{error:?}"))?;
    Ok(found_shifts[..shift_count]
        .iter()
        .map(|shift| unsafe { shift.assume_init_read() })
        .filter(|shift| shift.status == Shift::STATUS_TRUE && (shift.staff1_id() == Some(user_id) || shift.staff2_id() == Some(user_id)))
        .filter_map(|shift| {
            Some(ShiftRota {
                service_user: *users.iter().find(|user| user.id == shift.service_user_id)?,
                parent: company?,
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
