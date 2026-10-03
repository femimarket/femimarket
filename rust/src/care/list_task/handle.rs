use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::care::list_task::{CareListTask, KIND_CARE_LIST_TASK};
pub(crate) async fn list_task(
    db_service: &impl DbService,
    wanted: &CareListTask,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<CareListTask>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            KIND_CARE_LIST_TASK,
            |care_list_task: &CareListTask| {
                care_list_task.passes_filter(wanted, ops)
            },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|care_list_task| {
            unsafe { care_list_task.assume_init_mut() }.list_task()
        });
    Ok(count)
}
pub(crate) async fn post_list_task(
    db_service: &(impl DbService + IdService),
    body: CareListTask,
) -> Result<CareListTask, &'static str> {
    let next_id = db_service.next_id().await;
    let mut care_list_task = body;
    care_list_task.id = next_id.id();
    care_list_task.kind = u16::from(KIND_CARE_LIST_TASK);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&care_list_task as *const CareListTask) as *const u8,
                std::mem::size_of::<CareListTask>(),
            )
        })
        .await?;
    next_id.commit();
    care_list_task.post_list_task();
    Ok(care_list_task)
}
pub(crate) async fn put_list_task(
    db_service: &impl DbService,
    body: CareListTask,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListTask>(body.id).await? {
        Some(_) => {
            let mut care_list_task = body;
            care_list_task.kind = u16::from(KIND_CARE_LIST_TASK);
            care_list_task.put_list_task();
            db_service
                .update_with_id(
                    care_list_task.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_task as *const CareListTask) as *const u8,
                            std::mem::size_of::<CareListTask>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_task_user_id(
    db_service: &impl DbService,
    id: u64,
    user_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListTask>(id).await? {
        Some(mut care_list_task) => {
            care_list_task.user_id = user_id;
            care_list_task.patch_list_task_user_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_task as *const CareListTask) as *const u8,
                            std::mem::size_of::<CareListTask>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_task_slot_id(
    db_service: &impl DbService,
    id: u64,
    slot_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListTask>(id).await? {
        Some(mut care_list_task) => {
            care_list_task.slot_id = slot_id;
            care_list_task.patch_list_task_slot_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_task as *const CareListTask) as *const u8,
                            std::mem::size_of::<CareListTask>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_task_task_type(
    db_service: &impl DbService,
    id: u64,
    task_type: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListTask>(id).await? {
        Some(mut care_list_task) => {
            care_list_task.task_type = task_type;
            care_list_task.patch_list_task_task_type();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_task as *const CareListTask) as *const u8,
                            std::mem::size_of::<CareListTask>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
