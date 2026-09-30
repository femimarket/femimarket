use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::graph::list_link::{GraphListLink, KIND_GRAPH_LIST_LINK};
pub(crate) async fn list_link(
    db_service: &impl DbService,
    wanted: &GraphListLink,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<GraphListLink>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            KIND_GRAPH_LIST_LINK,
            |graph_list_link: &GraphListLink| {
                graph_list_link.passes_filter(wanted, ops)
            },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|graph_list_link| {
            unsafe { graph_list_link.assume_init_mut() }.list_link()
        });
    Ok(count)
}
pub(crate) async fn post_list_link(
    db_service: &(impl DbService + IdService),
    body: GraphListLink,
) -> Result<GraphListLink, &'static str> {
    let next_id = db_service.next_id().await;
    let mut graph_list_link = body;
    graph_list_link.id = next_id.id();
    graph_list_link.kind = u16::from(KIND_GRAPH_LIST_LINK);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&graph_list_link as *const GraphListLink) as *const u8,
                std::mem::size_of::<GraphListLink>(),
            )
        })
        .await?;
    next_id.commit();
    graph_list_link.post_list_link();
    Ok(graph_list_link)
}
pub(crate) async fn put_list_link(
    db_service: &impl DbService,
    body: GraphListLink,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<GraphListLink>(body.id).await? {
        Some(_) => {
            let mut graph_list_link = body;
            graph_list_link.kind = u16::from(KIND_GRAPH_LIST_LINK);
            graph_list_link.put_list_link();
            db_service
                .update_with_id(
                    graph_list_link.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&graph_list_link as *const GraphListLink) as *const u8,
                            std::mem::size_of::<GraphListLink>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_link_a_id(
    db_service: &impl DbService,
    id: u64,
    a_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<GraphListLink>(id).await? {
        Some(mut graph_list_link) => {
            graph_list_link.a_id = a_id;
            graph_list_link.patch_list_link_a_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&graph_list_link as *const GraphListLink) as *const u8,
                            std::mem::size_of::<GraphListLink>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_link_b_id(
    db_service: &impl DbService,
    id: u64,
    b_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<GraphListLink>(id).await? {
        Some(mut graph_list_link) => {
            graph_list_link.b_id = b_id;
            graph_list_link.patch_list_link_b_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&graph_list_link as *const GraphListLink) as *const u8,
                            std::mem::size_of::<GraphListLink>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_link_link_type(
    db_service: &impl DbService,
    id: u64,
    link_type: u8,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<GraphListLink>(id).await? {
        Some(mut graph_list_link) => {
            graph_list_link.link_type = link_type;
            graph_list_link.patch_list_link_link_type();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&graph_list_link as *const GraphListLink) as *const u8,
                            std::mem::size_of::<GraphListLink>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
