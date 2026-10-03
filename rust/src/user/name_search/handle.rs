use crate::user::list_id::UserListId;
use crate::user::name_search::UserNameSearchDto;
pub(crate) async fn name_search(
    db_service: &impl crate::db_service::DbService,
    media_dir: &str,
    user_name_search_dto: UserNameSearchDto,
    text: &[u8],
) -> Result<axum::body::Bytes, &'static str> {
    let query = text.trim_ascii();
    if query.is_empty() {
        return Err("the search text is empty");
    }
    let mut found: [std::mem::MaybeUninit<UserListId>; 1000] = unsafe {
        std::mem::MaybeUninit::uninit().assume_init()
    };
    let count = db_service
        .filter1000(
            crate::user::list_id::KIND_USER_LIST_ID,
            |_: &UserListId| true,
            &mut found,
        )
        .await?;
    if count == UserNameSearchDto::MAX_IDS {
        return Err("a read of 1,000 people is cut short");
    }
    let users = unsafe {
        std::slice::from_raw_parts(found.as_ptr() as *const UserListId, count)
    };
    let mut answer = [0u8; 21_000];
    let mut unwritten = &mut answer[..];
    let mut first = true;
    for chunk in users.chunks(8) {
        let mut ids = [0u64; 8];
        for (slot, user) in chunk.iter().enumerate() {
            ids[slot] = user.id;
        }
        let mut names = [[0u8; UserListId::DISPLAY_NAME_BYTES]; 8];
        let [n0, n1, n2, n3, n4, n5, n6, n7] = &mut names;
        let read = tokio::join!(
            UserListId::display_name(db_service, media_dir, ids[0], n0),
            UserListId::display_name(db_service, media_dir, ids[1], n1),
            UserListId::display_name(db_service, media_dir, ids[2], n2),
            UserListId::display_name(db_service, media_dir, ids[3], n3),
            UserListId::display_name(db_service, media_dir, ids[4], n4),
            UserListId::display_name(db_service, media_dir, ids[5], n5),
            UserListId::display_name(db_service, media_dir, ids[6], n6),
            UserListId::display_name(db_service, media_dir, ids[7], n7),
        );
        let lengths = [read.0, read.1, read.2, read.3, read.4, read.5, read.6, read.7];
        for slot in 0..chunk.len() {
            let name = &names[slot][..lengths[slot]?];
            let matches = query
                .split(|byte| *byte == b' ' || *byte == b'-')
                .filter(|typed| !typed.is_empty())
                .all(|typed| {
                    name
                        .split(|byte| *byte == b' ' || *byte == b'-')
                        .any(|word| {
                            word.len() >= typed.len()
                                && word[..typed.len()].eq_ignore_ascii_case(typed)
                        })
                });
            if matches {
                std::io::Write::write_fmt(
                        &mut unwritten,
                        format_args!("{}{}", if first { "" } else { "," }, ids[slot]),
                    )
                    .map_err(|_| "the answer is longer than 21,000 bytes")?;
                first = false;
            }
        }
    }
    let written = 21_000 - unwritten.len();
    Ok(axum::body::Bytes::copy_from_slice(&answer[..written]))
}
