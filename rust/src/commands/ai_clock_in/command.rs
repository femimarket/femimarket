use super::*;
pub async fn command(
    db_service: &(impl DbService + IdService),
    media_dir: &str,
    anthropic_url: &str,
    anthropic_api_key: &str,
    anthropic_model: &str,
    user_id: u64,
    post_id: u64,
    shift_id: u64,
    lat: f64,
    lon: f64,
    photo_asset_id: u64,
) -> Result<(), &'static str> {
    if anthropic_api_key.is_empty() {
        return Err("ANTHROPIC_API_KEY is not set");
    }
    let caller = match db_service.id::<UserListId>(user_id).await? {
        Some(caller) if caller.kind == u16::from(KIND_USER_LIST_ID) => caller,
        _ => return Err("the caller has no id record"),
    };
    let shift = match db_service.id::<CareListShift>(shift_id).await? {
        Some(shift)
            if shift.kind == u16::from(KIND_CARE_LIST_SHIFT)
                && (shift.staff_id == user_id
                    || caller.user_type == UserListId::USER_TYPE_MANAGEMENT) =>
        {
            shift
        }
        _ => return Err("no shift of this carer"),
    };
    let slot = match db_service.id::<CareListSlot>(shift.slot_id).await? {
        Some(slot) if slot.kind == u16::from(KIND_CARE_LIST_SLOT) => slot,
        _ => return Err("the shift's visit is not a slot"),
    };
    let client_id = slot.user_id;
    let text_of = |bytes: &[u8]| {
        String::from_utf8_lossy(&bytes[..bytes.iter().take_while(|byte| **byte != 0).count()])
            .into_owned()
    };
    fn line(document: &str, index: usize) -> Result<&str, &'static str> {
        document
            .split('\n')
            .nth(index)
            .map(str::trim)
            .ok_or("a person document has fewer than 16 lines")
    }
    fn name_of(document: &str) -> Result<String, &'static str> {
        let known_as = match line(document, 3)? {
            "" => "",
            _ => ", known as ",
        };
        Ok([
            line(document, 0)?,
            " ",
            line(document, 2)?,
            known_as,
            line(document, 3)?,
        ]
        .concat())
    }
    let mut documents = Vec::new();
    for (person_id, no_id, no_document) in [
        (
            client_id,
            "the visit's service user has no id record",
            "the visit's service user has no person document",
        ),
        (
            user_id,
            "the care worker has no id record",
            "the care worker has no person document",
        ),
    ] {
        let person = match db_service.id::<UserListId>(person_id).await? {
            Some(person) if person.kind == u16::from(KIND_USER_LIST_ID) => person,
            _ => return Err(no_id),
        };
        if person.asset_id == 0 {
            return Err(no_document);
        }
        let file = match db_service.id::<AssetListFile>(person.asset_id).await? {
            Some(file)
                if file.kind == u16::from(KIND_ASSET_LIST_FILE)
                    && file.asset_type == AssetListFile::ASSET_TYPE_TEXT =>
            {
                file
            }
            _ => return Err("a person document is not a text file"),
        };
        let mut file_name_bytes = [0u8; 24];
        let file_name = file.file_name(&mut file_name_bytes)?;
        let document = tokio::fs::read_to_string(std::path::Path::new(media_dir).join(file_name))
            .await
            .map_err(|error| {
                tracing::Span::current().record("message", tracing::field::display(&error));
                "failed to read a person document"
            })?;
        if document.len() > MAX_TEXT_BYTES {
            return Err("a person document is longer than 65,536 bytes");
        }
        documents.push(document);
    }
    let client_name = name_of(&documents[0])?;
    let carer_name = name_of(&documents[1])?;
    let address = [
        line(&documents[0], 9)?,
        line(&documents[0], 10)?,
        line(&documents[0], 11)?,
        line(&documents[0], 13)?,
    ]
    .into_iter()
    .filter(|part| !part.is_empty())
    .collect::<Vec<&str>>()
    .join(", ");
    let postcode = line(&documents[0], 13)?;
    let mut found_geos: [std::mem::MaybeUninit<GeoListGeo>; 1000] =
        unsafe { std::mem::MaybeUninit::uninit().assume_init() };
    let geo_count = db_service
        .filter1000(
            KIND_GEO_LIST_GEO,
            |geo: &GeoListGeo| {
                text_of(&geo.postcode)
                    .chars()
                    .filter(|character| !character.is_whitespace())
                    .eq(postcode
                        .chars()
                        .filter(|character| !character.is_whitespace()))
            },
            &mut found_geos,
        )
        .await?;
    let geo = (geo_count > 0).then(|| unsafe { found_geos[0].assume_init() });
    let sent = lat != 0.0 || lon != 0.0;
    let valid = sent && (-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lon);
    let distance_metres = match (valid, geo) {
        (true, Some(geo)) => {
            let d_lat = (geo.lat - lat).to_radians();
            let d_lon = (geo.long - lon).to_radians();
            let a = (d_lat / 2.0).sin().powi(2)
                + lat.to_radians().cos() * geo.lat.to_radians().cos() * (d_lon / 2.0).sin().powi(2);
            Some((2.0 * EARTH_RADIUS_METRES * a.sqrt().asin()).round() as u64)
        }
        _ => None,
    };
    let mut found_links: [std::mem::MaybeUninit<GraphListLink>; 1000] =
        unsafe { std::mem::MaybeUninit::uninit().assume_init() };
    let link_count = db_service
        .filter1000(
            KIND_GRAPH_LIST_LINK,
            |link: &GraphListLink| {
                link.b_id == client_id
                    && link.link_type == GraphListLink::LINK_TYPE_ASSET_TYPE_TEXT_CLOCK_IN
            },
            &mut found_links,
        )
        .await?;
    let mut log = None;
    for link in &found_links[..link_count] {
        match db_service
            .id::<AssetListFile>(unsafe { link.assume_init_ref() }.a_id)
            .await?
        {
            Some(file)
                if file.kind == u16::from(KIND_ASSET_LIST_FILE) && file.user_id == user_id =>
            {
                log = Some(file)
            }
            Some(_) => {}
            None => return Err("a clock-in link points at no file"),
        }
    }
    let earlier = match log {
        Some(log) => {
            let mut file_name_bytes = [0u8; 24];
            let file_name = log.file_name(&mut file_name_bytes)?;
            let earlier =
                tokio::fs::read_to_string(std::path::Path::new(media_dir).join(file_name))
                    .await
                    .map_err(|error| {
                        tracing::Span::current().record("message", tracing::field::display(&error));
                        "failed to read the clock-in file"
                    })?;
            if earlier.len() > MAX_TEXT_BYTES {
                return Err("the clock-in file is longer than 65,536 bytes");
            }
            Some(earlier)
        }
        None => None,
    };
    let mut found_bot_links: [std::mem::MaybeUninit<GraphListLink>; 1000] =
        unsafe { std::mem::MaybeUninit::uninit().assume_init() };
    let bot_link_count = db_service
        .filter1000(
            KIND_GRAPH_LIST_LINK,
            |link: &GraphListLink| link.link_type == GraphListLink::LINK_TYPE_USER_TYPE_CLOCK_IN,
            &mut found_bot_links,
        )
        .await?;
    let bot_link = match bot_link_count {
        1 => unsafe { found_bot_links[0].assume_init() },
        0 => return Err("no bot user is linked as the clock-in"),
        _ => return Err("more than one bot user is linked as the clock-in"),
    };
    let bot = match db_service.id::<UserListId>(bot_link.a_id).await? {
        Some(bot)
            if bot.kind == u16::from(KIND_USER_LIST_ID)
                && bot.user_type == UserListId::USER_TYPE_BOT =>
        {
            bot
        }
        _ => return Err("the clock-in link points at no bot user"),
    };
    const NO_PHOTO_REACTION_OR_QUOTE: &str =
        "\u{1f}0\u{1f}0\u{1f}0\u{1f}0\u{1f}0\u{1f}0\u{1f}0\u{1f}0\u{1f}0\u{1f}0\u{1f}\u{1f}0\u{1e}";
    let trigger = [TRIGGER, " ", client_id.to_string().as_str(), " - "].concat();
    let post = match db_service.id::<ChatListPost>(post_id).await? {
        Some(post) if post.kind == u16::from(KIND_CHAT_LIST_POST) && post.user_id == user_id => {
            post
        }
        _ => return Err("no chat of this user"),
    };
    let mut found_post_links: [std::mem::MaybeUninit<GraphListLink>; 1000] =
        unsafe { std::mem::MaybeUninit::uninit().assume_init() };
    let post_link_count = db_service
        .filter1000(
            KIND_GRAPH_LIST_LINK,
            |link: &GraphListLink| link.a_id == post.id,
            &mut found_post_links,
        )
        .await?;
    if post_link_count == 1000 {
        return Err("a read of 1,000 links is cut short");
    }
    let post_links = unsafe {
        std::slice::from_raw_parts(
            found_post_links.as_ptr() as *const GraphListLink,
            post_link_count,
        )
    };
    if !(post_links.iter().any(|link| {
        link.link_type == GraphListLink::LINK_TYPE_CHAT_POST_SHIFT && link.b_id == shift.id
    }) && post_links.iter().any(|link| {
        link.link_type == GraphListLink::LINK_TYPE_CHAT_LIST_POST_RECIPIENT && link.b_id == bot.id
    })) {
        return Err("the chat is not this shift's clock-in chat");
    }
    let mut found_replies: [std::mem::MaybeUninit<ChatListReply>; 1000] =
        unsafe { std::mem::MaybeUninit::uninit().assume_init() };
    let reply_count = db_service
        .filter1000(
            KIND_CHAT_LIST_REPLY,
            |reply: &ChatListReply| reply.post_id == post.id,
            &mut found_replies,
        )
        .await?;
    let replies = unsafe {
        std::slice::from_raw_parts(found_replies.as_ptr() as *const ChatListReply, reply_count)
    };
    let mut bot_file = None;
    let mut comments = Vec::new();
    for reply in replies
        .iter()
        .filter(|reply| reply.user_id == user_id || reply.user_id == bot.id)
    {
        let file = match db_service.id::<AssetListFile>(reply.asset_id).await? {
            Some(file)
                if file.kind == u16::from(KIND_ASSET_LIST_FILE)
                    && file.asset_type == AssetListFile::ASSET_TYPE_TEXT
                    && file.user_id == reply.user_id =>
            {
                file
            }
            _ => return Err("a reply of the chat is not its writer's text file"),
        };
        let mut file_name_bytes = [0u8; 24];
        let file_name = file.file_name(&mut file_name_bytes)?;
        let said = tokio::fs::read_to_string(std::path::Path::new(media_dir).join(file_name))
            .await
            .map_err(|error| {
                tracing::Span::current().record("message", tracing::field::display(&error));
                "failed to read a reply of the chat"
            })?;
        let body = match (said.is_empty(), said.strip_suffix(ENTRY)) {
            (true, _) => "",
            (false, Some(body)) => body,
            (false, None) => return Err("a reply of the chat does not end with U+001E"),
        };
        let speaker = match reply.user_id == bot.id {
            true => "Assistant",
            false => "Carer",
        };
        for comment in body.split(ENTRY).filter(|comment| !comment.is_empty()) {
            if comment.split(FIELD).count() != 14 {
                return Err("a comment of the chat is not 14 fields");
            }
            let mut fields = comment.split(FIELD);
            let time = fields
                .next()
                .ok_or("a comment of the chat has no time")?
                .parse::<i64>()
                .map_err(|_| "a comment's time in the chat is not a number")?;
            let text = fields.next().ok_or("a comment of the chat has no text")?;
            if !(reply.user_id == bot.id && text.starts_with(&trigger)) {
                comments.push((time, speaker, text.to_string()));
            }
        }
        if reply.user_id == bot.id {
            bot_file = Some(file);
        }
    }
    comments.sort_by_key(|(time, _, _)| *time);
    let given = match comments
        .iter()
        .find_map(|(_, speaker, said)| match *speaker {
            "Assistant" => said.strip_prefix(CODE_START),
            _ => None,
        }) {
        Some(rest) => match rest.as_bytes().get(..6) {
            Some(&[a, b, c, d, e, f]) => Some([a, b, c, d, e, f]),
            _ => return Err("the chat's clock-in code is not six characters"),
        },
        None => None,
    };
    let number = std::hash::BuildHasher::hash_one(
        &std::collections::hash_map::RandomState::new(),
        chrono::Utc::now().timestamp_nanos_opt(),
    ) % 1_000_000;
    let digits: [u8; 6] = match given {
        Some(digits) => digits,
        None => {
            std::array::from_fn(|place| b'0' + (number / 10u64.pow(5 - place as u32) % 10) as u8)
        }
    };
    let code = std::str::from_utf8(&digits).map_err(|_| "the clock-in code is not text")?;
    let conversation = comments
        .iter()
        .map(|(_, speaker, said)| [speaker, ": ", said.as_str()].concat())
        .collect::<Vec<String>>()
        .join("\n");
    if conversation.len() > MAX_TEXT_BYTES {
        return Err("the chat's conversation is longer than 65,536 bytes");
    }
    let image = match photo_asset_id {
        0 => None,
        _ => {
            let file = match db_service.id::<AssetListFile>(photo_asset_id).await? {
                Some(file)
                    if file.kind == u16::from(KIND_ASSET_LIST_FILE)
                        && file.asset_type == AssetListFile::ASSET_TYPE_IMAGE
                        && file.user_id == user_id =>
                {
                    file
                }
                _ => return Err("no photo of this user"),
            };
            let mut file_name_bytes = [0u8; 24];
            let file_name = file.file_name(&mut file_name_bytes)?;
            let bytes = tokio::fs::read(std::path::Path::new(media_dir).join(file_name))
                .await
                .map_err(|error| {
                    tracing::Span::current().record("message", tracing::field::display(&error));
                    "failed to read the photo"
                })?;
            let media_type = match file.mime {
                AssetListFile::MIME_IMAGE_PNG => "image/png",
                AssetListFile::MIME_IMAGE_JPG => "image/jpeg",
                _ => return Err("the photo is neither a png nor a jpg"),
            };
            Some(serde_json::json!(
                { "type" : "image", "source" : { "type" : "base64", "media_type" :
                media_type, "data" : base64::Engine::encode(&
                base64::engine::general_purpose::STANDARD, bytes) } }
            ))
        }
    };
    if geo_count == 1000 || link_count == 1000 || reply_count == 1000 {
        return Err("a read of 1,000 records is cut short");
    }
    let now = chrono::Utc::now();
    let mut text = String::new();
    write!(
        text,
        "Service user: {}.\nCare worker: {}.\nVisit: {} {} visit, {:02}:{:02} to {:02}:{:02}, planned to start between {:02}:{:02} and {:02}:{:02}, {} minutes long. Every time here is UTC.\nTime now: {}.\n",
        client_name, carer_name, DAYS[usize::from(slot.availability / 5)],
        PARTS[usize::from(slot.availability % 5)], shift.start_time / 3600, shift
        .start_time % 3600 / 60, shift.end_time / 3600, shift.end_time % 3600 / 60, slot
        .earliest_start / 60, slot.earliest_start % 60, slot.latest_start / 60, slot
        .latest_start % 60, slot.duration_mins, now.format("%A %Y-%m-%d %H:%M UTC"),
    )
        .map_err(|_| WRITE_FAILED)?;
    let minutes_late =
        (now.timestamp().rem_euclid(86_400) - i64::from(shift.start_time)).max(0) / 60;
    write!(
        text,
        "It is {} minutes after the visit's start time.\n",
        minutes_late
    )
    .map_err(|_| WRITE_FAILED)?;
    write!(text, "The service user's address is {}.\n", address).map_err(|_| WRITE_FAILED)?;
    write!(
        text,
        "The code the care worker must show on paper: {}.\n",
        code
    )
    .map_err(|_| WRITE_FAILED)?;
    match photo_asset_id {
        0 => text.push_str("No photo was sent with the latest message.\n"),
        _ => text.push_str("The care worker sent the photo attached with the latest message.\n"),
    }
    text.push_str(
        "\nEarlier clock-ins of this care worker at this service user, oldest first, one per line, fields separated by |:\n",
    );
    match earlier {
        Some(earlier) => {
            for entry in earlier.split(ENTRY).filter(|entry| !entry.is_empty()) {
                write!(text, "{}\n", entry.replace(FIELD, " | ")).map_err(|_| WRITE_FAILED)?;
            }
        }
        None => text.push_str("none\n"),
    }
    match conversation.is_empty() {
        false => write!(
            text,
            "\nThe conversation so far, oldest line first. Answer its last Carer line.\n{}",
            conversation
        )
        .map_err(|_| WRITE_FAILED)?,
        true => {
            text.push_str("\nThe care worker has not said anything yet. Open the conversation.")
        }
    }
    let tools = serde_json::json!(
        [{ "name" : "clock_in", "description" :
        "Record that the care worker has arrived and is clocked in. Call it once, only when you are satisfied.",
        "input_schema" : { "type" : "object", "properties" : { "client_notes" : { "type"
        : "string", "description" : "One line about the service user on arrival." },
        "clock_in_reason" : { "type" : "string", "description" :
        "One line saying why you accepted this clock-in." }, "late_reason" : { "type" :
        "string", "description" :
        "When more than 15 minutes late: the care worker's reason in their words. Empty otherwise."
        }, }, "required" : ["client_notes", "clock_in_reason", "late_reason"], }, }]
    );
    let mut content = vec![serde_json::json!({ "type" : "text", "text" : text })];
    content.extend(image);
    let timestamp = now.timestamp_millis().to_string();
    let lat_text = match sent {
        true => lat.to_string(),
        false => String::new(),
    };
    let lon_text = match sent {
        true => lon.to_string(),
        false => String::new(),
    };
    let distance = match distance_metres {
        Some(metres) => metres.to_string(),
        None => String::new(),
    };
    let photo = match photo_asset_id {
        0 => String::new(),
        _ => photo_asset_id.to_string(),
    };
    let late_minutes = minutes_late.to_string();
    let arrival = [
        timestamp.as_str(),
        lat_text.as_str(),
        lon_text.as_str(),
        distance.as_str(),
        photo.as_str(),
        late_minutes.as_str(),
    ];
    let answer = match given {
        None => None,
        Some(_) => {
            Some(
                crate::commands::ai_loop::command(
                        anthropic_url,
                        anthropic_api_key,
                        anthropic_model,
                        SYSTEM,
                        &tools,
                        vec![
                            serde_json::json!({ "role" : "user", "content" : content })
                        ],
                        String::new(),
                        |entry: String, name: String, input: serde_json::Value| async move {
                            let called = match name.as_str() {
                                "clock_in" => {
                                    match (
                                        input["client_notes"].as_str(),
                                        input["clock_in_reason"].as_str(),
                                        input["late_reason"].as_str(),
                                    ) {
                                        _ if !entry.is_empty() => Err("already clocked in"),
                                        (Some(_), Some(_), Some("")) if minutes_late > 15 => {
                                            Err(
                                                "more than 15 minutes late: clock_in needs the care worker's reason in late_reason",
                                            )
                                        }
                                        (
                                            Some(client_notes),
                                            Some(clock_in_reason),
                                            Some(late_reason),
                                        ) => {
                                            async {
                                                let fields = [
                                                    arrival[0],
                                                    arrival[1],
                                                    arrival[2],
                                                    arrival[3],
                                                    arrival[4],
                                                    client_notes,
                                                    clock_in_reason,
                                                    arrival[5],
                                                    late_reason,
                                                ];
                                                if fields
                                                    .iter()
                                                    .any(|field| {
                                                        field.contains(FIELD) || field.contains(ENTRY)
                                                            || field.contains('\0')
                                                    })
                                                {
                                                    return Err("a field holds a delimiter or a zero byte");
                                                }
                                                let mut line = fields.join(FIELD);
                                                line.push_str(ENTRY);
                                                match log {
                                                    Some(log) => {
                                                        let mut file_name_bytes = [0u8; 24];
                                                        let file_name = log.file_name(&mut file_name_bytes)?;
                                                        let mut handle = tokio::fs::OpenOptions::new()
                                                            .append(true)
                                                            .open(std::path::Path::new(media_dir).join(file_name))
                                                            .await
                                                            .map_err(|error| {
                                                                tracing::Span::current()
                                                                    .record("message", tracing::field::display(&error));
                                                                "the clock-in file could not be opened"
                                                            })?;
                                                        tokio::io::AsyncWriteExt::write_all(
                                                                &mut handle,
                                                                line.as_bytes(),
                                                            )
                                                            .await
                                                            .map_err(|error| {
                                                                tracing::Span::current()
                                                                    .record("message", tracing::field::display(&error));
                                                                "the clock-in file could not be written"
                                                            })?;
                                                    }
                                                    None => {
                                                        let file = crate::asset::list_file::handle::post_list_file(
                                                                db_service,
                                                                media_dir,
                                                                user_id,
                                                                AssetListFile::ASSET_TYPE_TEXT,
                                                                AssetListFile::MIME_TEXT_PLAIN,
                                                                line.as_bytes(),
                                                            )
                                                            .await?;
                                                        let next_id = db_service.next_id().await;
                                                        let mut link: GraphListLink = unsafe { std::mem::zeroed() };
                                                        link.id = next_id.id();
                                                        link.kind = u16::from(KIND_GRAPH_LIST_LINK);
                                                        link.a_id = file.id;
                                                        link.b_id = client_id;
                                                        link.link_type = GraphListLink::LINK_TYPE_ASSET_TYPE_TEXT_CLOCK_IN;
                                                        db_service
                                                            .create_with_id(unsafe {
                                                                std::slice::from_raw_parts(
                                                                    (&link as *const GraphListLink) as *const u8,
                                                                    std::mem::size_of::<GraphListLink>(),
                                                                )
                                                            })
                                                            .await?;
                                                        next_id.commit();
                                                    }
                                                }
                                                let mut clocked = shift;
                                                clocked.clock_in = now.timestamp().rem_euclid(86_400)
                                                    as u32;
                                                db_service
                                                    .update_with_id(
                                                        clocked.id,
                                                        unsafe {
                                                            std::slice::from_raw_parts(
                                                                (&clocked as *const CareListShift) as *const u8,
                                                                std::mem::size_of::<CareListShift>(),
                                                            )
                                                        },
                                                    )
                                                    .await?;
                                                Ok(line)
                                            }
                                                .await
                                        }
                                        _ => {
                                            Err(
                                                "clock_in takes client_notes, clock_in_reason and late_reason",
                                            )
                                        }
                                    }
                                }
                                _ => Err("no such tool"),
                            };
                            match called {
                                Ok(line) => (line, Ok(String::from("clocked in"))),
                                Err(error) => (entry, Err(error)),
                            }
                        },
                    )
                    .await?
                    .1,
            )
        }
    };
    let said = match &answer {
        Some(answer) => [answer.as_str(), "", ""],
        None => [CODE_START, code, CODE_END],
    };
    if said
        .iter()
        .any(|part| part.contains(FIELD) || part.contains(ENTRY) || part.contains('\0'))
    {
        return Err("the answer holds a delimiter of the chat or a zero byte");
    }
    let comment = [
        chrono::Utc::now().timestamp_millis().to_string().as_str(),
        FIELD,
        said[0],
        said[1],
        said[2],
        NO_PHOTO_REACTION_OR_QUOTE,
    ]
    .concat();
    match bot_file {
        Some(bot_file) => {
            let mut file_name_bytes = [0u8; 24];
            let file_name = bot_file.file_name(&mut file_name_bytes)?;
            let mut handle = tokio::fs::OpenOptions::new()
                .append(true)
                .open(std::path::Path::new(media_dir).join(file_name))
                .await
                .map_err(|error| {
                    tracing::Span::current().record("message", tracing::field::display(&error));
                    "the bot's reply file could not be opened"
                })?;
            tokio::io::AsyncWriteExt::write_all(&mut handle, comment.as_bytes())
                .await
                .map_err(|error| {
                    tracing::Span::current().record("message", tracing::field::display(&error));
                    "the bot's reply file could not be written"
                })?;
        }
        None => {
            let file = crate::asset::list_file::handle::post_list_file(
                db_service,
                media_dir,
                bot.id,
                AssetListFile::ASSET_TYPE_TEXT,
                AssetListFile::MIME_TEXT_PLAIN,
                comment.as_bytes(),
            )
            .await?;
            let mut reply: ChatListReply = unsafe { std::mem::zeroed() };
            reply.post_id = post.id;
            reply.user_id = bot.id;
            reply.asset_id = file.id;
            crate::chat::list_reply::handle::post_list_reply(
                db_service,
                bot.id,
                UserListId::USER_TYPE_BOT,
                reply,
            )
            .await?;
        }
    }
    Ok(())
}
