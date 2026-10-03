use axum::body::Bytes;
use crate::db_service::DbService;
use crate::chat::list_post::ChatListPost;
use crate::chat::list_reply::ChatListReply;
use crate::chat::list_post_filter::ChatListPostFilterDto;
pub(crate) async fn list_post_filter(
    db_service: &impl DbService,
    user_id: u64,
    user_type: u8,
    chat_list_post_filter_dto: ChatListPostFilterDto,
    text: &[u8],
) -> Result<Bytes, &'static str> {
    const MINUTE_MS: u64 = 60_000;
    let mut started = [0u64; ChatListPostFilterDto::MAX_IDS];
    let mut started_count = 0;
    let mut replied = [0u64; ChatListPostFilterDto::MAX_IDS];
    let mut replied_count = 0;
    let mut oldest_age_ms = 0u64;
    let mut youngest_age_ms = u64::MAX;
    let mut seen = [false; 3];
    let lines = text
        .strip_suffix(&[0x1e])
        .ok_or("the filter text does not end with U+001E")?;
    for line in lines.split(|byte| *byte == 0x1e) {
        let mut parts = line.split(|byte| *byte == 0x1f);
        let name = parts.next().ok_or("a filter line is empty")?;
        let (which, ids, count) = match name {
            b"started_by" => (0, &mut started, &mut started_count),
            b"replied_by" => (1, &mut replied, &mut replied_count),
            b"time" => {
                if seen[2] {
                    return Err("the filter text has two time lines");
                }
                seen[2] = true;
                match (parts.next(), parts.next()) {
                    (Some(b"any"), None) => {}
                    (Some(b"last_hour"), None) => youngest_age_ms = 60 * MINUTE_MS,
                    (Some(b"today"), None) => youngest_age_ms = 1440 * MINUTE_MS,
                    (Some(b"this_week"), None) => youngest_age_ms = 10080 * MINUTE_MS,
                    (Some(b"older"), None) => oldest_age_ms = 10080 * MINUTE_MS,
                    _ => {
                        return Err(
                            "the time line is not any, last_hour, today, this_week or older",
                        );
                    }
                }
                continue;
            }
            _ => return Err("a filter line is not started_by, replied_by or time"),
        };
        if seen[which] {
            return Err("the filter text has a people line twice");
        }
        seen[which] = true;
        for part in parts {
            if *count == ChatListPostFilterDto::MAX_IDS {
                return Err("a people line holds more than 1,000 ids");
            }
            ids[*count] = std::str::from_utf8(part)
                .map_err(|_| "a user id is not text")?
                .parse::<u64>()
                .map_err(|_| "a user id is not a number")?;
            *count += 1;
        }
    }
    if seen != [true; 3] {
        return Err("the filter text needs a started_by, a replied_by and a time line");
    }
    let mut found_posts: [std::mem::MaybeUninit<ChatListPost>; 1000] = unsafe {
        std::mem::MaybeUninit::uninit().assume_init()
    };
    let wanted: ChatListPost = unsafe { std::mem::zeroed() };
    let post_count = crate::chat::list_post::handle::list_post(
            db_service,
            user_id,
            user_type,
            &wanted,
            0,
            &mut found_posts,
        )
        .await?;
    if post_count == 1000 {
        return Err("a read of 1,000 posts is cut short");
    }
    let posts = unsafe {
        std::slice::from_raw_parts(
            found_posts.as_ptr() as *const ChatListPost,
            post_count,
        )
    };
    let now = chrono::Utc::now().timestamp_millis() as u64;
    let mut kept = [false; 1000];
    for (slot, post) in posts.iter().enumerate() {
        let age = now.saturating_sub(post.timestamp);
        kept[slot] = (started_count == 0
            || started[..started_count].contains(&post.user_id)) && age >= oldest_age_ms
            && age < youngest_age_ms;
    }
    let mut found_replies: [std::mem::MaybeUninit<ChatListReply>; 1000] = unsafe {
        std::mem::MaybeUninit::uninit().assume_init()
    };
    let reply_count = match replied_count {
        0 => 0,
        _ => {
            db_service
                .filter1000(
                    crate::chat::list_reply::KIND_CHAT_LIST_REPLY,
                    |reply: &ChatListReply| {
                        replied[..replied_count].contains(&reply.user_id)
                            && posts
                                .iter()
                                .zip(kept.iter())
                                .any(|(post, kept)| {
                                    *kept && post.id == reply.post_id
                                        && post.user_id != reply.user_id
                                })
                    },
                    &mut found_replies,
                )
                .await?
        }
    };
    if reply_count == 1000 {
        return Err("a read of 1,000 replies is cut short");
    }
    let replies = unsafe {
        std::slice::from_raw_parts(
            found_replies.as_ptr() as *const ChatListReply,
            reply_count,
        )
    };
    let mut answer = [0u8; 21_000];
    let mut unwritten = &mut answer[..];
    let mut first = true;
    for (slot, post) in posts.iter().enumerate() {
        let passes = kept[slot]
            && (replied_count == 0
                || replies.iter().any(|reply| reply.post_id == post.id));
        if passes {
            std::io::Write::write_fmt(
                    &mut unwritten,
                    format_args!("{}{}", if first { "" } else { "," }, post.id),
                )
                .map_err(|_| "the answer is longer than 21,000 bytes")?;
            first = false;
        }
    }
    let written = 21_000 - unwritten.len();
    Ok(Bytes::copy_from_slice(&answer[..written]))
}
