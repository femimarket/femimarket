use crate::db_service::DbService;
use crate::id_service::IdService;

use crate::care::list_doc::{CareListDoc, KIND_CARE_LIST_DOC};

pub(crate) async fn list_doc(db_service: &impl DbService, wanted: &CareListDoc, ops: u64) -> Result<Vec<CareListDoc>, Box<dyn std::error::Error + Send + Sync>> {
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<CareListDoc>; 1000]>::new_uninit().assume_init() };
    let count = db_service
        .filter1000(
            KIND_CARE_LIST_DOC,
            |doc: &CareListDoc| {
                doc.passes_filter(wanted, ops)
            },
            &mut found,
        )
        .await
        .map_err(|error| format!("{error:?}"))?;
    found[..count].iter_mut().for_each(|doc| unsafe { doc.assume_init_mut() }.list_doc());
    let mut docs = found[..count].iter().map(|doc| unsafe { doc.assume_init_read() }).collect::<Vec<_>>();
    docs.sort_by_key(|doc| doc.id);
    Ok(docs)
}

pub(crate) async fn post_list_doc(db_service: &(impl DbService + IdService), body: CareListDoc) -> Result<CareListDoc, Box<dyn std::error::Error + Send + Sync>> {
    let next_id = db_service.next_id().await;
    let mut doc = body;
    doc.id = next_id.id();
    doc.kind = u16::from(KIND_CARE_LIST_DOC);
    db_service.create_with_id(unsafe { std::slice::from_raw_parts((&doc as *const CareListDoc) as *const u8, std::mem::size_of::<CareListDoc>()) }).await.map_err(|error| format!("{error:?}"))?;
    next_id.commit();
    doc.post_list_doc();
    Ok(doc)
}

pub(crate) async fn put_list_doc(db_service: &impl DbService, body: CareListDoc) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListDoc>(body.id).await.map_err(|error| format!("{error:?}"))? {
        Some(_) => {
            let mut doc = body;
            doc.kind = u16::from(KIND_CARE_LIST_DOC);
            doc.put_list_doc();
            db_service.update_with_id(doc.id, unsafe { std::slice::from_raw_parts((&doc as *const CareListDoc) as *const u8, std::mem::size_of::<CareListDoc>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_doc_user_id(db_service: &impl DbService, id: u64, user_id: u64) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListDoc>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut doc) => {
            doc.user_id = user_id;
            doc.patch_list_doc_user_id();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&doc as *const CareListDoc) as *const u8, std::mem::size_of::<CareListDoc>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_doc_b_id(db_service: &impl DbService, id: u64, b_id: u64) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListDoc>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut doc) => {
            doc.b_id = b_id;
            doc.patch_list_doc_b_id();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&doc as *const CareListDoc) as *const u8, std::mem::size_of::<CareListDoc>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}

pub(crate) async fn patch_list_doc_doc_type(db_service: &impl DbService, id: u64, doc_type: u8) -> Result<Option<()>, Box<dyn std::error::Error + Send + Sync>> {
    match db_service.id::<CareListDoc>(id).await.map_err(|error| format!("{error:?}"))? {
        Some(mut doc) => {
            doc.doc_type = doc_type;
            doc.patch_list_doc_doc_type();
            db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&doc as *const CareListDoc) as *const u8, std::mem::size_of::<CareListDoc>()) }).await.map_err(|error| format!("{error:?}"))?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
