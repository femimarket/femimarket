use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::graph::list_group::{GraphListGroup, KIND_GRAPH_LIST_GROUP};
pub(crate) async fn list_group(
    db_service: &impl DbService,
    wanted: &GraphListGroup,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<GraphListGroup>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            KIND_GRAPH_LIST_GROUP,
            |graph_list_group: &GraphListGroup| {
                graph_list_group.passes_filter(wanted, ops)
            },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|graph_list_group| {
            unsafe { graph_list_group.assume_init_mut() }.list_group()
        });
    Ok(count)
}
pub(crate) async fn post_list_group(
    db_service: &(impl DbService + IdService),
    body: GraphListGroup,
) -> Result<GraphListGroup, &'static str> {
    let next_id = db_service.next_id().await;
    let mut graph_list_group = body;
    graph_list_group.id = next_id.id();
    graph_list_group.kind = u16::from(KIND_GRAPH_LIST_GROUP);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&graph_list_group as *const GraphListGroup) as *const u8,
                std::mem::size_of::<GraphListGroup>(),
            )
        })
        .await?;
    next_id.commit();
    graph_list_group.post_list_group();
    Ok(graph_list_group)
}
pub(crate) async fn put_list_group(
    db_service: &impl DbService,
    body: GraphListGroup,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<GraphListGroup>(body.id).await? {
        Some(_) => {
            let mut graph_list_group = body;
            graph_list_group.kind = u16::from(KIND_GRAPH_LIST_GROUP);
            graph_list_group.put_list_group();
            db_service
                .update_with_id(
                    graph_list_group.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&graph_list_group as *const GraphListGroup) as *const u8,
                            std::mem::size_of::<GraphListGroup>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_group_name(
    db_service: &impl DbService,
    id: u64,
    name: [u8; 32],
) -> Result<Option<()>, &'static str> {
    match db_service.id::<GraphListGroup>(id).await? {
        Some(mut graph_list_group) => {
            graph_list_group.name = name;
            graph_list_group.patch_list_group_name();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&graph_list_group as *const GraphListGroup) as *const u8,
                            std::mem::size_of::<GraphListGroup>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
