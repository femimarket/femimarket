use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::ui::list_instance::{UiListInstance, KIND_UI_LIST_INSTANCE};
pub(crate) async fn list_instance(
    db_service: &impl DbService,
    user_id: u64,
    user_type: u8,
    wanted: &UiListInstance,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<UiListInstance>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            crate::ui::list_instance::KIND_UI_LIST_INSTANCE,
            |ui_list_instance: &UiListInstance| {
                ui_list_instance.passes_filter(wanted, ops)
                    && (user_type
                        == crate::user::list_id::UserListId::USER_TYPE_MANAGEMENT
                        || ui_list_instance.user_id == user_id)
            },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|ui_list_instance| {
            unsafe { ui_list_instance.assume_init_mut() }.list_instance()
        });
    Ok(count)
}
pub(crate) async fn post_list_instance(
    db_service: &(impl DbService + IdService),
    body: UiListInstance,
) -> Result<UiListInstance, &'static str> {
    let next_id = db_service.next_id().await;
    let mut found: [std::mem::MaybeUninit<UiListInstance>; 1000] = unsafe {
        std::mem::MaybeUninit::uninit().assume_init()
    };
    let count = db_service
        .filter1000(
            crate::ui::list_instance::KIND_UI_LIST_INSTANCE,
            |held: &UiListInstance| {
                held.user_id == body.user_id && held.screen_id == body.screen_id
                    && held.arg_a == body.arg_a
            },
            &mut found,
        )
        .await?;
    if count != 0 {
        let mut held = unsafe { found[0].assume_init() };
        held.post_list_instance();
        return Ok(held);
    }
    let mut ui_list_instance = body;
    ui_list_instance.id = next_id.id();
    ui_list_instance.kind = u16::from(crate::ui::list_instance::KIND_UI_LIST_INSTANCE);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&ui_list_instance as *const UiListInstance) as *const u8,
                64,
            )
        })
        .await?;
    next_id.commit();
    ui_list_instance.post_list_instance();
    Ok(ui_list_instance)
}
pub(crate) async fn put_list_instance(
    db_service: &impl DbService,
    body: UiListInstance,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UiListInstance>(body.id).await? {
        Some(_) => {
            let mut ui_list_instance = body;
            ui_list_instance.kind = u16::from(KIND_UI_LIST_INSTANCE);
            ui_list_instance.put_list_instance();
            db_service
                .update_with_id(
                    ui_list_instance.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&ui_list_instance as *const UiListInstance) as *const u8,
                            std::mem::size_of::<UiListInstance>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_instance_user_id(
    db_service: &impl DbService,
    id: u64,
    user_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UiListInstance>(id).await? {
        Some(mut ui_list_instance) => {
            ui_list_instance.user_id = user_id;
            ui_list_instance.patch_list_instance_user_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&ui_list_instance as *const UiListInstance) as *const u8,
                            std::mem::size_of::<UiListInstance>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_instance_screen_id(
    db_service: &impl DbService,
    id: u64,
    screen_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UiListInstance>(id).await? {
        Some(mut ui_list_instance) => {
            ui_list_instance.screen_id = screen_id;
            ui_list_instance.patch_list_instance_screen_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&ui_list_instance as *const UiListInstance) as *const u8,
                            std::mem::size_of::<UiListInstance>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_instance_arg_a(
    db_service: &impl DbService,
    id: u64,
    arg_a: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UiListInstance>(id).await? {
        Some(mut ui_list_instance) => {
            ui_list_instance.arg_a = arg_a;
            ui_list_instance.patch_list_instance_arg_a();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&ui_list_instance as *const UiListInstance) as *const u8,
                            std::mem::size_of::<UiListInstance>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_instance_asset_id(
    db_service: &impl DbService,
    id: u64,
    asset_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UiListInstance>(id).await? {
        Some(mut ui_list_instance) => {
            ui_list_instance.asset_id = asset_id;
            ui_list_instance.patch_list_instance_asset_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&ui_list_instance as *const UiListInstance) as *const u8,
                            std::mem::size_of::<UiListInstance>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
