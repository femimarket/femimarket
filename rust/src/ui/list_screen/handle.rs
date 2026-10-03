use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::ui::list_screen::{UiListScreen, KIND_UI_LIST_SCREEN};
pub(crate) async fn list_screen(
    db_service: &impl DbService,
    wanted: &UiListScreen,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<UiListScreen>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            crate::ui::list_screen::KIND_UI_LIST_SCREEN,
            |ui_list_screen: &UiListScreen| ui_list_screen.passes_filter(wanted, ops),
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|ui_list_screen| {
            unsafe { ui_list_screen.assume_init_mut() }.list_screen()
        });
    Ok(count)
}
pub(crate) async fn post_list_screen(
    db_service: &(impl DbService + IdService),
    body: UiListScreen,
) -> Result<UiListScreen, &'static str> {
    let next_id = db_service.next_id().await;
    let mut ui_list_screen = body;
    ui_list_screen.id = next_id.id();
    ui_list_screen.kind = u16::from(KIND_UI_LIST_SCREEN);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&ui_list_screen as *const UiListScreen) as *const u8,
                std::mem::size_of::<UiListScreen>(),
            )
        })
        .await?;
    next_id.commit();
    ui_list_screen.post_list_screen();
    Ok(ui_list_screen)
}
pub(crate) async fn put_list_screen(
    db_service: &impl DbService,
    body: UiListScreen,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UiListScreen>(body.id).await? {
        Some(_) => {
            let mut ui_list_screen = body;
            ui_list_screen.kind = u16::from(KIND_UI_LIST_SCREEN);
            ui_list_screen.put_list_screen();
            db_service
                .update_with_id(
                    ui_list_screen.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&ui_list_screen as *const UiListScreen) as *const u8,
                            std::mem::size_of::<UiListScreen>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_screen_asset_id(
    db_service: &impl DbService,
    id: u64,
    asset_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UiListScreen>(id).await? {
        Some(mut ui_list_screen) => {
            ui_list_screen.asset_id = asset_id;
            ui_list_screen.patch_list_screen_asset_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&ui_list_screen as *const UiListScreen) as *const u8,
                            std::mem::size_of::<UiListScreen>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_screen_name(
    db_service: &impl DbService,
    id: u64,
    name: [u8; 40],
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UiListScreen>(id).await? {
        Some(mut ui_list_screen) => {
            ui_list_screen.name = name;
            ui_list_screen.patch_list_screen_name();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&ui_list_screen as *const UiListScreen) as *const u8,
                            std::mem::size_of::<UiListScreen>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
