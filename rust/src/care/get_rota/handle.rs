use crate::db_service::DbService;

use super::CareGetRota;
use crate::care::list_rota_shift::{CareListRotaShift, KIND_CARE_LIST_ROTA_SHIFT};
use crate::care::list_shift::CareListShift;
use crate::user::list_user::{UserListUser, KIND_USER_LIST_USER};

pub(crate) async fn get_rota(
    user_db_service: &impl DbService,
    assigned_to_db_service: &impl DbService,
    shift_db_service: &impl DbService,
    company_id: u64,
) -> Result<Vec<CareGetRota>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found_users = unsafe { Box::<[std::mem::MaybeUninit<UserListUser>; 1000]>::new_uninit().assume_init() };
    let user_count = user_db_service
        .filter1000(KIND_USER_LIST_USER, |user: &UserListUser| user.company_id() == Some(company_id), &mut found_users)
        .await
        .map_err(|error| format!("{error:?}"))?;
    let users_of_company = found_users[..user_count].iter().map(|user| unsafe { user.assume_init_read() }.id).collect::<Vec<_>>();
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<CareListRotaShift>; 1000]>::new_uninit().assume_init() };
    let count = assigned_to_db_service.limit1000(KIND_CARE_LIST_ROTA_SHIFT, &mut found).await.map_err(|error| format!("{error:?}"))?;
    let mut care_get_rotas = Vec::new();
    for assigned_to in found[..count].iter().map(|assigned_to| unsafe { assigned_to.assume_init_read() }) {
        let shift = shift_db_service
            .id::<CareListShift>(assigned_to.shift_id)
            .await
            .map_err(|error| format!("{error:?}"))?
            .ok_or_else(|| format!("assigned_to {} points at no shift {}", assigned_to.id, assigned_to.shift_id))?;
        if users_of_company.contains(&shift.user_id) {
            care_get_rotas.push(CareGetRota {
                id: assigned_to.rota_id,
                user_id: assigned_to.staff_id,
                assigned_to_id: assigned_to.id,
                shift_id: shift.id,
                _pad: [0; 32],
            });
        }
    }
    Ok(care_get_rotas)
}
