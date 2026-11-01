use super::*;
pub(super) async fn engine_files(
    db_service: &(impl DbService + IdService),
    user_id: u64,
) -> Result<(AssetListFile, AssetListFile), &'static str> {
    let mut found_links: [std::mem::MaybeUninit<GraphListLink>; 1000] =
        unsafe { std::mem::MaybeUninit::uninit().assume_init() };
    let rules_link_count = db_service
        .filter1000(
            KIND_GRAPH_LIST_LINK,
            |link: &GraphListLink| {
                link.link_type == GraphListLink::LINK_TYPE_ASSET_TYPE_TEXT_ROTA_RULES
            },
            &mut found_links,
        )
        .await?;
    let mut rules_file = None;
    for link in &found_links[..rules_link_count] {
        if let Some(file) = db_service
            .id::<AssetListFile>(unsafe { link.assume_init_ref() }.a_id)
            .await?
        {
            if file.kind == u16::from(KIND_ASSET_LIST_FILE)
                && file.asset_type == AssetListFile::ASSET_TYPE_TEXT
                && file.user_id == user_id
            {
                rules_file = Some(file);
            }
        }
    }
    let rules = rules_file.ok_or("the engine wrote no rules file from the rules text")?;
    let travel_link_count = db_service
        .filter1000(
            KIND_GRAPH_LIST_LINK,
            |link: &GraphListLink| {
                link.link_type == GraphListLink::LINK_TYPE_ASSET_TYPE_TEXT_ROTA_TRAVEL
                    && link.b_id == rules.id
            },
            &mut found_links,
        )
        .await?;
    let mut travel_file = None;
    for link in &found_links[..travel_link_count] {
        if let Some(file) = db_service
            .id::<AssetListFile>(unsafe { link.assume_init_ref() }.a_id)
            .await?
        {
            if file.kind == u16::from(KIND_ASSET_LIST_FILE)
                && file.asset_type == AssetListFile::ASSET_TYPE_TEXT
                && file.user_id == user_id
            {
                travel_file = Some(file);
            }
        }
    }
    let travel = travel_file.ok_or("the engine wrote no travel file from the travel text")?;
    Ok((rules, travel))
}
