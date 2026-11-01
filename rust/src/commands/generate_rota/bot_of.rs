use super::*;
pub(super) async fn bot_of(
    db_service: &(impl DbService + IdService),
) -> Result<UserListId, &'static str> {
    let mut found_links: [std::mem::MaybeUninit<GraphListLink>; 1000] =
        unsafe { std::mem::MaybeUninit::uninit().assume_init() };
    let bot_link_count = db_service
        .filter1000(
            KIND_GRAPH_LIST_LINK,
            |link: &GraphListLink| link.link_type == GraphListLink::LINK_TYPE_USER_TYPE_ROTA,
            &mut found_links,
        )
        .await?;
    let bot_link = match bot_link_count {
        1 => unsafe { found_links[0].assume_init() },
        0 => return Err("no bot user is linked as the rota"),
        _ => return Err("more than one bot user is linked as the rota"),
    };
    match db_service.id::<UserListId>(bot_link.a_id).await? {
        Some(bot)
            if bot.kind == u16::from(KIND_USER_LIST_ID)
                && bot.user_type == UserListId::USER_TYPE_BOT =>
        {
            Ok(bot)
        }
        _ => Err("the rota link points at no bot user"),
    }
}
