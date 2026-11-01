use crate::user::get_name1000::UserGetName1000Dto;
use crate::user::list_id::UserListId;
pub(crate) async fn get_name1000(
    db_service: &impl crate::db_service::DbService,
    media_dir: &str,
    _user_get_name1000_dto: UserGetName1000Dto,
    text: &[u8],
) -> Result<axum::body::Bytes, &'static str> {
    let mut ids = [0u64; UserGetName1000Dto::MAX_IDS];
    let mut count = 0;
    for part in text.trim_ascii().split(|byte| *byte == b',') {
        if count == UserGetName1000Dto::MAX_IDS {
            return Err("the file holds more than 1,000 ids");
        }
        ids[count] = std::str::from_utf8(part)
            .map_err(|_| "a user id is not text")?
            .parse::<u64>()
            .map_err(|_| "a user id is not a number")?;
        count += 1;
    }
    let mut answer = [0u8; UserGetName1000Dto::MAX_IDS * (UserListId::DISPLAY_NAME_BYTES + 1)];
    let mut written = 0;
    for chunk in ids[..count].chunks(8) {
        let mut wanted = [0u64; 8];
        wanted[..chunk.len()].copy_from_slice(chunk);
        let mut names = [[0u8; UserListId::DISPLAY_NAME_BYTES]; 8];
        let [n0, n1, n2, n3, n4, n5, n6, n7] = &mut names;
        let read = tokio::join!(
            UserListId::display_name(db_service, media_dir, wanted[0], n0),
            UserListId::display_name(db_service, media_dir, wanted[1], n1),
            UserListId::display_name(db_service, media_dir, wanted[2], n2),
            UserListId::display_name(db_service, media_dir, wanted[3], n3),
            UserListId::display_name(db_service, media_dir, wanted[4], n4),
            UserListId::display_name(db_service, media_dir, wanted[5], n5),
            UserListId::display_name(db_service, media_dir, wanted[6], n6),
            UserListId::display_name(db_service, media_dir, wanted[7], n7),
        );
        let lengths = [
            read.0, read.1, read.2, read.3, read.4, read.5, read.6, read.7,
        ];
        for slot in 0..chunk.len() {
            let length = lengths[slot]?;
            if written > 0 {
                answer[written] = 0x1f;
                written += 1;
            }
            answer[written..written + length].copy_from_slice(&names[slot][..length]);
            written += length;
        }
    }
    Ok(axum::body::Bytes::copy_from_slice(&answer[..written]))
}
