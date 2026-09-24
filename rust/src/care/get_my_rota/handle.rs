use crate::db_service::DbService;

use crate::care::get_my_rota::CareGetMyRota;
use crate::care::list_shift::{CareListShift, KIND_CARE_LIST_SHIFT};
use crate::user::list_user::{UserListUser, KIND_USER_LIST_USER};

pub(crate) async fn get_my_rota(user_db_service: &impl DbService, shift_db_service: &impl DbService, user_id: u64) -> Result<Vec<CareGetMyRota>, Box<dyn std::error::Error + Send + Sync>> {
    let company_id = user_db_service
        .id::<UserListUser>(user_id)
        .await
        .map_err(|error| format!("{error:?}"))?
        .and_then(|user| user.company_id())
        .ok_or_else(|| format!("user {user_id} has no company_id"))?;
    let mut found_users = unsafe { Box::<[std::mem::MaybeUninit<UserListUser>; 1000]>::new_uninit().assume_init() };
    let user_count = user_db_service
        .filter1000(KIND_USER_LIST_USER, |user: &UserListUser| user.company_id() == Some(company_id), &mut found_users)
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
        .id::<UserListUser>(company_id)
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
    let mut found_shifts = unsafe { Box::<[std::mem::MaybeUninit<CareListShift>; 1000]>::new_uninit().assume_init() };
    let shift_count = shift_db_service
        .filter1000(KIND_CARE_LIST_SHIFT, |shift: &CareListShift| shift.company_id == company_id, &mut found_shifts)
        .await
        .map_err(|error| format!("{error:?}"))?;
    Ok(found_shifts[..shift_count]
        .iter()
        .map(|shift| unsafe { shift.assume_init_read() })
        .filter(|shift| shift.status == CareListShift::STATUS_TRUE && (shift.staff1_id() == Some(user_id) || shift.staff2_id() == Some(user_id)))
        .filter_map(|shift| {
            Some(CareGetMyRota {
                service_user: *users.iter().find(|user| user.id == shift.service_user_id)?,
                parent: company?,
                staffs: [
                    shift
                        .staff1_id()
                        .and_then(|staff_id| users.iter().find(|user| user.id == staff_id).copied())
                        .unwrap_or(unsafe { std::mem::zeroed::<UserListUser>() }),
                    shift
                        .staff2_id()
                        .and_then(|staff_id| users.iter().find(|user| user.id == staff_id).copied())
                        .unwrap_or(unsafe { std::mem::zeroed::<UserListUser>() }),
                ],
                shift,
            })
        })
        .collect())
}
