use crate::db_service::DbService;
use crate::id_service::IdService;

use crate::user::list_org_link::{UserListOrgLink, KIND_USER_LIST_ORG_LINK};

pub(crate) async fn list_org_link(db_service: &impl DbService, wanted: &UserListOrgLink, ops: u64) -> Result<Vec<UserListOrgLink>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<UserListOrgLink>; 1000]>::new_uninit().assume_init() };
    let count = db_service
        .filter1000(
            KIND_USER_LIST_ORG_LINK,
            |link: &UserListOrgLink| {
                link.passes_filter(wanted, ops)
            },
            &mut found,
        )
        .await
        .map_err(|error| format!("{error:?}"))?;
    found[..count].iter_mut().for_each(|link| unsafe { link.assume_init_mut() }.list_org_link());
    Ok(found[..count].iter().map(|link| unsafe { link.assume_init_read() }).collect())
}

pub(crate) async fn post_list_org_link(db_service: &(impl DbService + IdService), body: UserListOrgLink) -> Result<UserListOrgLink, Box<dyn std::error::Error + Send + Sync>> {
    let next_id = db_service.next_id().await;
    let mut link = body;
    link.id = next_id.id();
    link.kind = u16::from(KIND_USER_LIST_ORG_LINK);
    db_service.create_with_id(unsafe { std::slice::from_raw_parts((&link as *const UserListOrgLink) as *const u8, std::mem::size_of::<UserListOrgLink>()) }).await.map_err(|error| format!("{error:?}"))?;
    next_id.commit();
    link.post_list_org_link();
    Ok(link)
}

pub(crate) async fn put_list_org_link(db_service: &impl DbService, body: UserListOrgLink) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<UserListOrgLink>(body.id).await.map_err(|error| format!("{error:?}"))? {
        Some(_) => {
            let mut link = body;
            link.kind = u16::from(KIND_USER_LIST_ORG_LINK);
            link.put_list_org_link();
            db_service.update_with_id(link.id, unsafe { std::slice::from_raw_parts((&link as *const UserListOrgLink) as *const u8, std::mem::size_of::<UserListOrgLink>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_org_link_org_id(db_service: &impl DbService, id: u64, org_id: u64) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<UserListOrgLink>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut link) => {
            link.org_id = org_id;
            link.patch_list_org_link_org_id();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&link as *const UserListOrgLink) as *const u8, std::mem::size_of::<UserListOrgLink>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_org_link_b_id(db_service: &impl DbService, id: u64, b_id: u64) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<UserListOrgLink>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut link) => {
            link.b_id = b_id;
            link.patch_list_org_link_b_id();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&link as *const UserListOrgLink) as *const u8, std::mem::size_of::<UserListOrgLink>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_org_link_b_kind(db_service: &impl DbService, id: u64, b_kind: u8) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<UserListOrgLink>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut link) => {
            link.b_kind = b_kind;
            link.patch_list_org_link_b_kind();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&link as *const UserListOrgLink) as *const u8, std::mem::size_of::<UserListOrgLink>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
