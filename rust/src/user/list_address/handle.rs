use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::user::list_address::{UserListAddress, KIND_USER_LIST_ADDRESS};
pub(crate) async fn list_address(
    db_service: &impl DbService,
    wanted: &UserListAddress,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<UserListAddress>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            KIND_USER_LIST_ADDRESS,
            |user_list_address: &UserListAddress| {
                user_list_address.passes_filter(wanted, ops)
            },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|user_list_address| {
            unsafe { user_list_address.assume_init_mut() }.list_address()
        });
    Ok(count)
}
pub(crate) async fn post_list_address(
    db_service: &(impl DbService + IdService),
    body: UserListAddress,
) -> Result<UserListAddress, &'static str> {
    let next_id = db_service.next_id().await;
    let mut user_list_address = body;
    user_list_address.id = next_id.id();
    user_list_address.kind = u16::from(KIND_USER_LIST_ADDRESS);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&user_list_address as *const UserListAddress) as *const u8,
                std::mem::size_of::<UserListAddress>(),
            )
        })
        .await?;
    next_id.commit();
    user_list_address.post_list_address();
    Ok(user_list_address)
}
pub(crate) async fn put_list_address(
    db_service: &impl DbService,
    body: UserListAddress,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListAddress>(body.id).await? {
        Some(_) => {
            let mut user_list_address = body;
            user_list_address.kind = u16::from(KIND_USER_LIST_ADDRESS);
            user_list_address.put_list_address();
            db_service
                .update_with_id(
                    user_list_address.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&user_list_address as *const UserListAddress) as *const u8,
                            std::mem::size_of::<UserListAddress>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_address_user_id(
    db_service: &impl DbService,
    id: u64,
    user_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListAddress>(id).await? {
        Some(mut user_list_address) => {
            user_list_address.user_id = user_id;
            user_list_address.patch_list_address_user_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&user_list_address as *const UserListAddress) as *const u8,
                            std::mem::size_of::<UserListAddress>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_address_address1(
    db_service: &impl DbService,
    id: u64,
    address1: [u8; 12],
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListAddress>(id).await? {
        Some(mut user_list_address) => {
            user_list_address.address1 = address1;
            user_list_address.patch_list_address_address1();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&user_list_address as *const UserListAddress) as *const u8,
                            std::mem::size_of::<UserListAddress>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_address_address2(
    db_service: &impl DbService,
    id: u64,
    address2: [u8; 10],
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListAddress>(id).await? {
        Some(mut user_list_address) => {
            user_list_address.address2 = address2;
            user_list_address.patch_list_address_address2();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&user_list_address as *const UserListAddress) as *const u8,
                            std::mem::size_of::<UserListAddress>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_address_town(
    db_service: &impl DbService,
    id: u64,
    town: [u8; 8],
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListAddress>(id).await? {
        Some(mut user_list_address) => {
            user_list_address.town = town;
            user_list_address.patch_list_address_town();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&user_list_address as *const UserListAddress) as *const u8,
                            std::mem::size_of::<UserListAddress>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_address_postcode(
    db_service: &impl DbService,
    id: u64,
    postcode: [u8; 8],
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListAddress>(id).await? {
        Some(mut user_list_address) => {
            user_list_address.postcode = postcode;
            user_list_address.patch_list_address_postcode();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&user_list_address as *const UserListAddress) as *const u8,
                            std::mem::size_of::<UserListAddress>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_address_country(
    db_service: &impl DbService,
    id: u64,
    country: [u8; 2],
) -> Result<Option<()>, &'static str> {
    match db_service.id::<UserListAddress>(id).await? {
        Some(mut user_list_address) => {
            user_list_address.country = country;
            user_list_address.patch_list_address_country();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&user_list_address as *const UserListAddress) as *const u8,
                            std::mem::size_of::<UserListAddress>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
