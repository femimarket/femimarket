use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::care::list_doc::{CareListDoc, KIND_CARE_LIST_DOC};
pub(crate) async fn list_doc(
    db_service: &impl DbService,
    wanted: &CareListDoc,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<CareListDoc>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            KIND_CARE_LIST_DOC,
            |care_list_doc: &CareListDoc| { care_list_doc.passes_filter(wanted, ops) },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|care_list_doc| unsafe { care_list_doc.assume_init_mut() }.list_doc());
    Ok(count)
}
pub(crate) async fn post_list_doc(
    db_service: &(impl DbService + IdService),
    body: CareListDoc,
) -> Result<CareListDoc, &'static str> {
    let next_id = db_service.next_id().await;
    let mut care_list_doc = body;
    care_list_doc.id = next_id.id();
    care_list_doc.kind = u16::from(KIND_CARE_LIST_DOC);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&care_list_doc as *const CareListDoc) as *const u8,
                std::mem::size_of::<CareListDoc>(),
            )
        })
        .await?;
    next_id.commit();
    care_list_doc.post_list_doc();
    Ok(care_list_doc)
}
pub(crate) async fn put_list_doc(
    db_service: &impl DbService,
    body: CareListDoc,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListDoc>(body.id).await? {
        Some(_) => {
            let mut care_list_doc = body;
            care_list_doc.kind = u16::from(KIND_CARE_LIST_DOC);
            care_list_doc.put_list_doc();
            db_service
                .update_with_id(
                    care_list_doc.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_doc as *const CareListDoc) as *const u8,
                            std::mem::size_of::<CareListDoc>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_doc_user_id(
    db_service: &impl DbService,
    id: u64,
    user_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListDoc>(id).await? {
        Some(mut care_list_doc) => {
            care_list_doc.user_id = user_id;
            care_list_doc.patch_list_doc_user_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_doc as *const CareListDoc) as *const u8,
                            std::mem::size_of::<CareListDoc>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_doc_b_id(
    db_service: &impl DbService,
    id: u64,
    b_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListDoc>(id).await? {
        Some(mut care_list_doc) => {
            care_list_doc.b_id = b_id;
            care_list_doc.patch_list_doc_b_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_doc as *const CareListDoc) as *const u8,
                            std::mem::size_of::<CareListDoc>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_doc_doc_type(
    db_service: &impl DbService,
    id: u64,
    doc_type: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<CareListDoc>(id).await? {
        Some(mut care_list_doc) => {
            care_list_doc.doc_type = doc_type;
            care_list_doc.patch_list_doc_doc_type();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&care_list_doc as *const CareListDoc) as *const u8,
                            std::mem::size_of::<CareListDoc>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
