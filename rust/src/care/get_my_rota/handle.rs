use crate::db_service::DbService;

use crate::care::get_my_rota::CareGetMyRota;
use crate::care::list_rota_shift::{CareListRotaShift, KIND_CARE_LIST_ROTA_SHIFT};
use crate::care::list_shift::CareListShift;
use crate::user::list_user::{UserListUser, KIND_USER_LIST_USER};

pub(crate) async fn get_my_rota(
    user_db_service: &impl DbService,
    assigned_to_db_service: &impl DbService,
    shift_db_service: &impl DbService,
    user_id: u64,
) -> Result<Vec<CareGetMyRota>, Box<dyn std::error::Error + Send + Sync>> {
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
    let mut found_assigned_tos = unsafe { Box::<[std::mem::MaybeUninit<CareListRotaShift>; 1000]>::new_uninit().assume_init() };
    let assigned_to_count = assigned_to_db_service
        .limit1000(KIND_CARE_LIST_ROTA_SHIFT, &mut found_assigned_tos)
        .await
        .map_err(|error| format!("{error:?}"))?;
    let assigned_tos = found_assigned_tos[..assigned_to_count].iter().map(|assigned_to| unsafe { assigned_to.assume_init_read() }).collect::<Vec<_>>();
    let mut care_get_my_rotas = Vec::new();
    for shift_id in assigned_tos.iter().filter(|assigned_to| assigned_to.staff_id == user_id).map(|assigned_to| assigned_to.shift_id) {
        let shift = shift_db_service
            .id::<CareListShift>(shift_id)
            .await
            .map_err(|error| format!("{error:?}"))?
            .ok_or_else(|| format!("assigned_to points at no shift {shift_id}"))?;
        let mut staffs = [unsafe { std::mem::zeroed::<UserListUser>() }; 2];
        for (slot, staff_id) in assigned_tos.iter().filter(|assigned_to| assigned_to.shift_id == shift_id).map(|assigned_to| assigned_to.staff_id).enumerate() {
            match (staffs.get_mut(slot), users.iter().find(|user| user.id == staff_id)) {
                (Some(staff), Some(found)) => *staff = *found,
                _ => {}
            }
        }
        match (users.iter().find(|user| user.id == shift.user_id), company) {
            (Some(service_user), Some(parent)) => care_get_my_rotas.push(CareGetMyRota { service_user: *service_user, parent, staffs, shift }),
            _ => {}
        }
    }
    Ok(care_get_my_rotas)
}
