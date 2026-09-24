use crate::db_service::DbService;

use super::CareGetRota;
use crate::care::assigned_to::AssignedTo;
use crate::care::list_assigned_to::KIND_CARE_LIST_ASSIGNED_TO;
use crate::care::list_shift::CareListShift;
use crate::user::list_user::UserListUser;

pub(crate) async fn get_rota(
    user_db_service: &impl DbService,
    assigned_to_db_service: &impl DbService,
    shift_db_service: &impl DbService,
    company_id: u64,
) -> Result<Vec<CareGetRota>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<AssignedTo>; 1000]>::new_uninit().assume_init() };
    let count = assigned_to_db_service.limit1000(KIND_CARE_LIST_ASSIGNED_TO, &mut found).await.map_err(|error| format!("{error:?}"))?;
    let mut care_get_rotas = Vec::new();
    for assigned_to in found[..count].iter().map(|assigned_to| unsafe { assigned_to.assume_init_read() }) {
        let shift = shift_db_service
            .id::<CareListShift>(assigned_to.shift_id)
            .await
            .map_err(|error| format!("{error:?}"))?
            .ok_or_else(|| format!("assigned_to {} points at no shift {}", assigned_to.id, assigned_to.shift_id))?;
        if shift.company_id == company_id {
            let mut user = user_db_service
                .id::<UserListUser>(assigned_to.staff_id)
                .await
                .map_err(|error| format!("{error:?}"))?
                .ok_or_else(|| format!("assigned_to {} points at no user {}", assigned_to.id, assigned_to.staff_id))?;
            user.set_password(None);
            care_get_rotas.push(CareGetRota { user, assigned_to, shift });
        }
    }
    Ok(care_get_rotas)
}
