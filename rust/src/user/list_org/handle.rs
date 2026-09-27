use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::user::list_org::{UserListOrg, KIND_USER_LIST_ORG};
pub(crate) async fn list_org(
    db_service: &impl DbService,
    wanted: &UserListOrg,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<UserListOrg>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            KIND_USER_LIST_ORG,
            |user_list_org: &UserListOrg| { user_list_org.passes_filter(wanted, ops) },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|user_list_org| unsafe { user_list_org.assume_init_mut() }.list_org());
    Ok(count)
}
pub(crate) async fn post_list_org(
    db_service: &(impl DbService + IdService),
    body: UserListOrg,
) -> Result<UserListOrg, &'static str> {
    let next_id = db_service.next_id().await;
    let mut user_list_org = body;
    user_list_org.id = next_id.id();
    user_list_org.kind = u16::from(KIND_USER_LIST_ORG);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&user_list_org as *const UserListOrg) as *const u8,
                std::mem::size_of::<UserListOrg>(),
            )
        })
        .await?;
    next_id.commit();
    user_list_org.post_list_org();
    Ok(user_list_org)
}
pub(crate) async fn put_list_org(
    db_service: &impl DbService,
    body: UserListOrg,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListOrg>(body.id).await? {
        Some(_) => {
            let mut user_list_org = body;
            user_list_org.kind = u16::from(KIND_USER_LIST_ORG);
            user_list_org.put_list_org();
            db_service
                .update_with_id(
                    user_list_org.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&user_list_org as *const UserListOrg) as *const u8,
                            std::mem::size_of::<UserListOrg>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_org_name(
    db_service: &impl DbService,
    id: u64,
    name: [u8; 48],
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListOrg>(id).await? {
        Some(mut user_list_org) => {
            user_list_org.name = name;
            user_list_org.patch_list_org_name();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&user_list_org as *const UserListOrg) as *const u8,
                            std::mem::size_of::<UserListOrg>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
