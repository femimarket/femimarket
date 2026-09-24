use crate::db_service::DbService;

use crate::care::shifts::Shift;

pub(crate) async fn list_service_user_shifts(db_service: &impl DbService, id: u64) -> Result<Vec<Shift>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<Shift>; 1000]>::new_uninit().assume_init() };
    let count = db_service
        .filter1000(|shift: &Shift| shift.service_user_id == id, &mut found)
        .await
        .map_err(|error| format!("{error:?}"))?;
    let mut shifts = found[..count].iter().map(|shift| unsafe { shift.assume_init_read() }).collect::<Vec<_>>();
    shifts.sort_by_key(|shift| (shift.availability % 5, shift.availability));
    Ok(shifts)
}
