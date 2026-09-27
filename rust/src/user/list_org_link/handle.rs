use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::user::list_org_link::{UserListOrgLink, KIND_USER_LIST_ORG_LINK};
pub(crate) async fn list_org_link(
    db_service: &impl DbService,
    wanted: &UserListOrgLink,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<UserListOrgLink>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            KIND_USER_LIST_ORG_LINK,
            |user_list_org_link: &UserListOrgLink| {
                user_list_org_link.passes_filter(wanted, ops)
            },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|user_list_org_link| {
            unsafe { user_list_org_link.assume_init_mut() }.list_org_link()
        });
    Ok(count)
}
pub(crate) async fn post_list_org_link(
    db_service: &(impl DbService + IdService),
    body: UserListOrgLink,
) -> Result<UserListOrgLink, &'static str> {
    let next_id = db_service.next_id().await;
    let mut user_list_org_link = body;
    user_list_org_link.id = next_id.id();
    user_list_org_link.kind = u16::from(KIND_USER_LIST_ORG_LINK);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&user_list_org_link as *const UserListOrgLink) as *const u8,
                std::mem::size_of::<UserListOrgLink>(),
            )
        })
        .await?;
    next_id.commit();
    user_list_org_link.post_list_org_link();
    Ok(user_list_org_link)
}
pub(crate) async fn put_list_org_link(
    db_service: &impl DbService,
    body: UserListOrgLink,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListOrgLink>(body.id).await? {
        Some(_) => {
            let mut user_list_org_link = body;
            user_list_org_link.kind = u16::from(KIND_USER_LIST_ORG_LINK);
            user_list_org_link.put_list_org_link();
            db_service
                .update_with_id(
                    user_list_org_link.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&user_list_org_link as *const UserListOrgLink) as *const u8,
                            std::mem::size_of::<UserListOrgLink>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_org_link_org_id(
    db_service: &impl DbService,
    id: u64,
    org_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListOrgLink>(id).await? {
        Some(mut user_list_org_link) => {
            user_list_org_link.org_id = org_id;
            user_list_org_link.patch_list_org_link_org_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&user_list_org_link as *const UserListOrgLink) as *const u8,
                            std::mem::size_of::<UserListOrgLink>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_org_link_b_id(
    db_service: &impl DbService,
    id: u64,
    b_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListOrgLink>(id).await? {
        Some(mut user_list_org_link) => {
            user_list_org_link.b_id = b_id;
            user_list_org_link.patch_list_org_link_b_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&user_list_org_link as *const UserListOrgLink) as *const u8,
                            std::mem::size_of::<UserListOrgLink>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_org_link_b_kind(
    db_service: &impl DbService,
    id: u64,
    b_kind: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListOrgLink>(id).await? {
        Some(mut user_list_org_link) => {
            user_list_org_link.b_kind = b_kind;
            user_list_org_link.patch_list_org_link_b_kind();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&user_list_org_link as *const UserListOrgLink) as *const u8,
                            std::mem::size_of::<UserListOrgLink>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
