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
            |org: &UserListOrg| { org.passes_filter(wanted, ops) },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|org| unsafe { org.assume_init_mut() }.list_org());
    Ok(count)
}
pub(crate) async fn post_list_org(
    db_service: &(impl DbService + IdService),
    body: UserListOrg,
) -> Result<UserListOrg, &'static str> {
    let next_id = db_service.next_id().await;
    let mut org = body;
    org.id = next_id.id();
    org.kind = u16::from(KIND_USER_LIST_ORG);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&org as *const UserListOrg) as *const u8,
                std::mem::size_of::<UserListOrg>(),
            )
        })
        .await?;
    next_id.commit();
    org.post_list_org();
    Ok(org)
}
pub(crate) async fn put_list_org(
    db_service: &impl DbService,
    body: UserListOrg,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListOrg>(body.id).await? {
        Some(_) => {
            let mut org = body;
            org.kind = u16::from(KIND_USER_LIST_ORG);
            org.put_list_org();
            db_service
                .update_with_id(
                    org.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&org as *const UserListOrg) as *const u8,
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
        Some(mut org) => {
            org.name = name;
            org.patch_list_org_name();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&org as *const UserListOrg) as *const u8,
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
