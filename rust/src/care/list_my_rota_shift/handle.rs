use crate::db_service::DbService;

use crate::care::list_my_rota_shift::CareListMyRotaShift;
use crate::care::list_rota_shift::{CareListRotaShift, KIND_CARE_LIST_ROTA_SHIFT};
use crate::care::list_shift::CareListShift;
use crate::user::list_user::UserListUser;

pub(crate) async fn list_my_rota_shift(
    user_db_service: &impl DbService,
    rota_shift_db_service: &impl DbService,
    shift_db_service: &impl DbService,
    user_id: u64,
) -> Result<Vec<CareListMyRotaShift>, Box<dyn std::error::Error + Send + Sync>> {
    let company_id = user_db_service
        .id::<UserListUser>(user_id)
        .await
        .map_err(|error| format!("{error:?}"))?
        .and_then(|user| user.company_id())
        .ok_or_else(|| format!("user {user_id} has no company_id"))?;
    let mut found_rota_shifts = unsafe { Box::<[std::mem::MaybeUninit<CareListRotaShift>; 1000]>::new_uninit().assume_init() };
    let rota_shift_count = rota_shift_db_service
        .limit1000(KIND_CARE_LIST_ROTA_SHIFT, &mut found_rota_shifts)
        .await
        .map_err(|error| format!("{error:?}"))?;
    let rota_shifts = found_rota_shifts[..rota_shift_count].iter().map(|rota_shift| unsafe { rota_shift.assume_init_read() }).collect::<Vec<_>>();
    let mut my_rota_shifts = Vec::new();
    for rota_shift in rota_shifts.iter().filter(|rota_shift| rota_shift.staff_id == user_id) {
        let shift = shift_db_service
            .id::<CareListShift>(rota_shift.shift_id)
            .await
            .map_err(|error| format!("{error:?}"))?
            .ok_or_else(|| format!("rota shift points at no shift {}", rota_shift.shift_id))?;
        let mut staffs = [0u64; 2];
        for (slot, staff_id) in rota_shifts.iter().filter(|other| other.shift_id == rota_shift.shift_id).map(|other| other.staff_id).enumerate() {
            match staffs.get_mut(slot) {
                Some(staff) => *staff = staff_id,
                None => {}
            }
        }
        my_rota_shifts.push(CareListMyRotaShift {
            id: rota_shift.id,
            service_user_id: shift.user_id,
            parent_id: company_id,
            staff1_id: staffs[0],
            staff2_id: staffs[1],
            shift_id: shift.id,
            _pad: [0; 16],
        });
    }
    Ok(my_rota_shifts)
}
