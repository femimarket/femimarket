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
    let plan_count = db_service
        .filter1000(
            KIND_GRAPH_LIST_LINK,
            |link: &GraphListLink| {
                link.b_id == client_id
                    && link.link_type == GraphListLink::LINK_TYPE_ASSET_TYPE_TEXT_CARE_PLAN
            },
            &mut found_links,
        )
        .await?;
    let plan = match plan_count {
        0 => None,
        _ => {
            let file = match db_service
                .id::<AssetListFile>(unsafe { found_links[0].assume_init_ref() }.a_id)
                .await?
            {
                Some(file)
                    if file.kind == u16::from(KIND_ASSET_LIST_FILE)
                        && file.asset_type == AssetListFile::ASSET_TYPE_TEXT =>
                {
                    file
                }
                _ => return Err("the care plan is not a text file"),
            };
            let mut file_name_bytes = [0u8; 24];
            let file_name = file.file_name(&mut file_name_bytes)?;
            let plan = tokio::fs::read_to_string(std::path::Path::new(media_dir).join(file_name))
                .await
                .map_err(|error| {
                    tracing::Span::current().record("message", tracing::field::display(&error));
                    "failed to read the care plan"
                })?;
            if plan.len() > MAX_TEXT_BYTES {
                return Err("the care plan is longer than 65,536 bytes");
            }
            Some(plan)
        }
    };
    let link_count = db_service
        .filter1000(
            KIND_GRAPH_LIST_LINK,
            |link: &GraphListLink| {
                link.b_id == client_id
                    && link.link_type == GraphListLink::LINK_TYPE_ASSET_TYPE_TEXT_CLOCK_OUT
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
            None => return Err("a clock-out link points at no file"),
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
                        "failed to read the clock-out file"
                    })?;
            if earlier.len() > MAX_TEXT_BYTES {
                return Err("the clock-out file is longer than 65,536 bytes");
            }
            Some(earlier)
        }
        None => None,
    };
    let clock_in_count = db_service
        .filter1000(
            KIND_GRAPH_LIST_LINK,
            |link: &GraphListLink| {
                link.b_id == client_id
                    && link.link_type == GraphListLink::LINK_TYPE_ASSET_TYPE_TEXT_CLOCK_IN
            },
            &mut found_links,
        )
        .await?;
    let mut clock_in_file = None;
    for link in &found_links[..clock_in_count] {
        match db_service
            .id::<AssetListFile>(unsafe { link.assume_init_ref() }.a_id)
            .await?
        {
            Some(file)
                if file.kind == u16::from(KIND_ASSET_LIST_FILE) && file.user_id == user_id =>
            {
                clock_in_file = Some(file)
            }
            Some(_) => {}
            None => return Err("a clock-in link points at no file"),
        }
    }
    let clock_ins = match clock_in_file {
        Some(clock_in_file) => {
            let mut file_name_bytes = [0u8; 24];
            let file_name = clock_in_file.file_name(&mut file_name_bytes)?;
            let clock_ins =
                tokio::fs::read_to_string(std::path::Path::new(media_dir).join(file_name))
                    .await
                    .map_err(|error| {
                        tracing::Span::current().record("message", tracing::field::display(&error));
                        "failed to read the clock-in file"
                    })?;
            if clock_ins.len() > MAX_TEXT_BYTES {
                return Err("the clock-in file is longer than 65,536 bytes");
            }
            Some(clock_ins)
        }
        None => None,
    };
    let last_timestamp = |entries: &str,
                          missing: &'static str,
                          unreadable: &'static str|
     -> Result<i64, &'static str> {
        let entry = entries
            .split(ENTRY)
            .filter(|entry| !entry.is_empty())
            .last()
            .ok_or(missing)?;
        let timestamp = entry.split(FIELD).next().ok_or(missing)?;
        timestamp.parse::<i64>().map_err(|_| unreadable)
    };
    let last_clock_in = clock_ins
        .as_deref()
        .map(|entries| {
            last_timestamp(
                entries,
                "the clock-in file holds no entry",
                "the last clock-in's timestamp is not a number",
            )
        })
        .transpose()?;
    let last_clock_out = earlier
        .as_deref()
        .map(|entries| {
            last_timestamp(
                entries,
                "the clock-out file holds no entry",
                "the last clock-out's timestamp is not a number",
            )
        })
        .transpose()?;
    let clocked_in = last_clock_in.is_some_and(|last_clock_in| {
        last_clock_out.is_none_or(|last_clock_out| last_clock_in > last_clock_out)
    });
    let mut found_bot_links: [std::mem::MaybeUninit<GraphListLink>; 1000] =
        unsafe { std::mem::MaybeUninit::uninit().assume_init() };
    let bot_link_count = db_service
        .filter1000(
            KIND_GRAPH_LIST_LINK,
            |link: &GraphListLink| link.link_type == GraphListLink::LINK_TYPE_USER_TYPE_CLOCK_OUT,
            &mut found_bot_links,
        )
        .await?;
    let bot_link = match bot_link_count {
        1 => unsafe { found_bot_links[0].assume_init() },
        0 => return Err("no bot user is linked as the clock-out"),
        _ => return Err("more than one bot user is linked as the clock-out"),
    };
    let bot = match db_service.id::<UserListId>(bot_link.a_id).await? {
        Some(bot)
            if bot.kind == u16::from(KIND_USER_LIST_ID)
                && bot.user_type == UserListId::USER_TYPE_BOT =>
        {
            bot
        }
        _ => return Err("the clock-out link points at no bot user"),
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
        return Err("the chat is not this shift's clock-out chat");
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
    let conversation = comments
        .iter()
        .map(|(_, speaker, said)| [speaker, ": ", said.as_str()].concat())
        .collect::<Vec<String>>()
        .join("\n");
    if conversation.len() > MAX_TEXT_BYTES {
        return Err("the chat's conversation is longer than 65,536 bytes");
    }
    let answer = match clocked_in {
        false => NOT_CLOCKED_IN.to_string(),
        true => {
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
                            tracing::Span::current()
                                .record("message", tracing::field::display(&error));
                            "failed to read the photo"
                        })?;
                    let media_type = match file.mime {
                        AssetListFile::MIME_IMAGE_PNG => "image/png",
                        AssetListFile::MIME_IMAGE_JPG => "image/jpeg",
                        _ => return Err("the photo is neither a png nor a jpg"),
                    };
                    Some(serde_json::json!(
                        { "type" : "image", "source" : { "type" : "base64",
                        "media_type" : media_type, "data" : base64::Engine::encode(&
                        base64::engine::general_purpose::STANDARD, bytes) } }
                    ))
                }
            };
            if geo_count == 1000
                || plan_count == 1000
                || link_count == 1000
                || clock_in_count == 1000
                || reply_count == 1000
            {
                return Err("a read of 1,000 records is cut short");
            }
            let now = chrono::Utc::now();
            let mut text = String::new();
            write!(
                text,
                "Service user: {}.\nCare worker: {}.\nVisit: {} {} visit, {:02}:{:02} to {:02}:{:02}, planned to start between {:02}:{:02} and {:02}:{:02}, {} minutes long. Every time here is UTC.\nTime now: {}.\n",
                client_name, carer_name, DAYS[usize::from(slot.availability / 5)],
                PARTS[usize::from(slot.availability % 5)], shift.start_time / 3600, shift
                .start_time % 3600 / 60, shift.end_time / 3600, shift.end_time % 3600 /
                60, slot.earliest_start / 60, slot.earliest_start % 60, slot.latest_start
                / 60, slot.latest_start % 60, slot.duration_mins, now
                .format("%A %Y-%m-%d %H:%M UTC"),
            )
                .map_err(|_| WRITE_FAILED)?;
            let minutes_from_end = ((now.timestamp() - i64::from(shift.end_time) + 43_200)
                .rem_euclid(86_400)
                - 43_200)
                / 60;
            match minutes_from_end < 0 {
                true => write!(
                    text,
                    "It is {} minutes before the visit's end time.\n",
                    -minutes_from_end
                )
                .map_err(|_| WRITE_FAILED)?,
                false => write!(
                    text,
                    "It is {} minutes after the visit's end time.\n",
                    minutes_from_end
                )
                .map_err(|_| WRITE_FAILED)?,
            }
            match (sent, valid) {
                (false, _) => {
                    text.push_str("The care worker's phone sent no position.\n")
                }
                (true, false) => {
                    write!(
                        text,
                        "The care worker's phone reports latitude {}, longitude {}, which is not a valid position.\n",
                        lat, lon
                    )
                        .map_err(|_| WRITE_FAILED)?
                }
                (true, true) => {
                    write!(
                        text,
                        "The care worker's phone reports latitude {}, longitude {}.\n",
                        lat, lon
                    )
                        .map_err(|_| WRITE_FAILED)?
                }
            }
            match distance_metres {
                Some(metres) => write!(
                    text,
                    "The service user's address is {}; the phone is {} metres from it.\n",
                    address, metres
                )
                .map_err(|_| WRITE_FAILED)?,
                None => write!(
                    text,
                    "The service user's address is {}; the distance is not known.\n",
                    address
                )
                .map_err(|_| WRITE_FAILED)?,
            }
            match photo_asset_id {
                0 => text.push_str("No photo was sent.\n"),
                _ => text.push_str("The care worker sent the photo attached.\n"),
            }
            match plan {
                Some(_) => {
                    text.push_str("The service user's care plan is the text before these facts.\n")
                }
                None => text.push_str("Care plan: none on file.\n"),
            }
            text.push_str(
                "\nEarlier clock-outs of this care worker at this service user, oldest first, one per line, fields separated by |:\n",
            );
            match earlier {
                Some(earlier) => {
                    for entry in earlier.split(ENTRY).filter(|entry| !entry.is_empty()) {
                        write!(text, "{}\n", entry.replace(FIELD, " | "))
                            .map_err(|_| WRITE_FAILED)?;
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
                true => text.push_str(
                    "\nThe care worker has not said anything yet. Open the conversation.",
                ),
            }
            let tools = serde_json::json!(
                [{ "name" : "clock_out", "description" :
                "Record that the visit is complete and the care worker is clocked out. Call it once, only when you know everything your instructions list.",
                "input_schema" : { "type" : "object", "properties" : { "tasks" : { "type"
                : "array", "maxItems" : TASK_SLOTS, "description" :
                "Every task the care plan says is due at this visit, each confirmed by the worker by name.",
                "items" : { "type" : "object", "properties" : { "name" : { "type" :
                "string", "description" : "The task as the care plan names it." },
                "outcome" : { "type" : "string", "enum" : TASK_OUTCOMES }, "note" : {
                "type" : "string", "description" :
                "What the worker noticed while doing it, or why it was not completed; empty when there is nothing."
                }, }, "required" : ["name", "outcome", "note"], }, }, "medications" : {
                "type" : "array", "maxItems" : MEDICATION_SLOTS, "description" :
                "Each dose or medicine due at this visit, as the worker reported it.",
                "items" : { "type" : "object", "properties" : { "name" : { "type" :
                "string", "description" :
                "The dose or medicine, such as morning dosette or paracetamol." },
                "outcome" : { "type" : "string", "enum" : MEDICATION_OUTCOMES }, "note" :
                { "type" : "string", "description" :
                "The reason when it was not given, or anything worth noting; empty when there is nothing."
                }, }, "required" : ["name", "outcome", "note"], }, }, "marks_noticed" : {
                "type" : "string", "enum" : ["yes", "no"], "description" :
                "Whether the worker noticed any marks, bruises, wounds or sore skin." },
                "marks" : { "type" : "array", "maxItems" : MARK_SLOTS, "description" :
                "Each mark the worker noticed; empty when marks_noticed is no.", "items"
                : { "type" : "object", "properties" : { "where" : { "type" : "string",
                "description" : "Where on the body." }, "what" : { "type" : "string",
                "description" : "What it looks like." }, "reported_to" : { "type" :
                "string", "description" : "Who it was reported to." }, }, "required" :
                ["where", "what", "reported_to"], }, }, "food_and_drink" : { "type" :
                "string", "description" : "What the service user ate and drank." },
                "client_notes" : { "type" : "string", "description" :
                "How the service user was during the visit." }, "incidents" : { "type" :
                "string", "description" :
                "Anything that happened, such as a fall or an injury; empty when nothing happened."
                }, "incidents_reported_to" : { "type" : "string", "description" :
                "Who each incident was reported to; empty when nothing happened." },
                "home_left_safe" : { "type" : "string", "description" :
                "How the home was left, such as the door locked and the key safe closed."
                }, "clock_out_reason" : { "type" : "string", "description" :
                "One line saying why you are satisfied the visit is complete." },
                "early_late_reason" : { "type" : "string", "description" :
                "When it is more than 15 minutes before or after the visit's end time: the worker's reason for leaving early or late, in their words. Empty otherwise."
                }, }, "required" : ["tasks", "medications", "marks_noticed", "marks",
                "food_and_drink", "client_notes", "incidents", "incidents_reported_to",
                "home_left_safe", "clock_out_reason", "early_late_reason"], }, }]
            );
            let mut content: Vec<serde_json::Value> = plan
                .iter()
                .map(|plan| {
                    let care_plan = ["Care plan:\n", plan.trim()].concat();
                    serde_json::json!(
                        { "type" : "text", "text" : care_plan, "cache_control" : { "type"
                        : "ephemeral" } }
                    )
                })
                .collect();
            content.push(serde_json::json!({ "type" : "text", "text" : text }));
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
            let departure = [
                timestamp.as_str(),
                lat_text.as_str(),
                lon_text.as_str(),
                distance.as_str(),
                photo.as_str(),
            ];
            let (_, answer) = crate::commands::ai_loop::command(
                    anthropic_url,
                    anthropic_api_key,
                    anthropic_model,
                    SYSTEM,
                    &tools,
                    vec![serde_json::json!({ "role" : "user", "content" : content })],
                    String::new(),
                    |entry: String, name: String, input: serde_json::Value| async move {
                        let called = match name.as_str() {
                            "clock_out" => {
                                match (
                                    input["tasks"].as_array(),
                                    input["medications"].as_array(),
                                    input["marks_noticed"].as_str(),
                                    input["marks"].as_array(),
                                    input["food_and_drink"].as_str(),
                                    input["client_notes"].as_str(),
                                    input["incidents"].as_str(),
                                    input["incidents_reported_to"].as_str(),
                                    input["home_left_safe"].as_str(),
                                    input["clock_out_reason"].as_str(),
                                    input["early_late_reason"].as_str(),
                                ) {
                                    _ if !entry.is_empty() => Err("already clocked out"),
                                    (
                                        Some(_),
                                        Some(_),
                                        Some(_),
                                        Some(_),
                                        Some(_),
                                        Some(_),
                                        Some(_),
                                        Some(_),
                                        Some(_),
                                        Some(_),
                                        Some(""),
                                    ) if minutes_from_end.abs() > 15 => {
                                        Err(
                                            "more than 15 minutes before or after the visit's end time: clock_out needs the care worker's reason in early_late_reason",
                                        )
                                    }
                                    (
                                        Some(tasks),
                                        Some(medications),
                                        Some(marks_noticed),
                                        Some(marks),
                                        Some(food_and_drink),
                                        Some(client_notes),
                                        Some(incidents),
                                        Some(incidents_reported_to),
                                        Some(home_left_safe),
                                        Some(clock_out_reason),
                                        Some(early_late_reason),
                                    ) => {
                                        async {
                                            if tasks.len() > TASK_SLOTS {
                                                return Err("more than 50 tasks");
                                            }
                                            if medications.len() > MEDICATION_SLOTS {
                                                return Err("more than 50 medications");
                                            }
                                            if marks.len() > MARK_SLOTS {
                                                return Err("more than 10 marks");
                                            }
                                            match (marks_noticed, marks.len()) {
                                                ("yes", 0) => {
                                                    return Err("marks_noticed is yes but no mark is given");
                                                }
                                                ("no", 0) | ("yes", _) => {}
                                                ("no", _) => {
                                                    return Err("marks_noticed is no but marks are given");
                                                }
                                                _ => return Err("marks_noticed is neither yes nor no"),
                                            }
                                            if tasks
                                                .iter()
                                                .any(|task| {
                                                    !matches!(
                                                        task["outcome"].as_str(), Some(outcome) if TASK_OUTCOMES
                                                        .contains(& outcome)
                                                    )
                                                })
                                            {
                                                return Err(
                                                    "a task's outcome is not one of the task outcomes",
                                                );
                                            }
                                            if medications
                                                .iter()
                                                .any(|medication| {
                                                    !matches!(
                                                        medication["outcome"].as_str(), Some(outcome) if
                                                        MEDICATION_OUTCOMES.contains(& outcome)
                                                    )
                                                })
                                            {
                                                return Err(
                                                    "a medication's outcome is not one of the medication outcomes",
                                                );
                                            }
                                            let slots = |
                                                items: &Vec<serde_json::Value>,
                                                keys: &[&str],
                                                count: usize,
                                                missing: &'static str,
                                            | -> Result<Vec<String>, &'static str> {
                                                let filled = items
                                                    .iter()
                                                    .map(|item| {
                                                        keys
                                                            .iter()
                                                            .map(|key| {
                                                                item[*key].as_str().map(str::to_string).ok_or(missing)
                                                            })
                                                            .collect::<Result<Vec<String>, &'static str>>()
                                                    })
                                                    .collect::<Result<Vec<Vec<String>>, &'static str>>()?;
                                                Ok(
                                                    filled
                                                        .into_iter()
                                                        .flatten()
                                                        .chain(std::iter::repeat(String::new()))
                                                        .take(count * keys.len())
                                                        .collect(),
                                                )
                                            };
                                            let task_fields = slots(
                                                tasks,
                                                &["name", "outcome", "note"],
                                                TASK_SLOTS,
                                                "a task needs a name, an outcome and a note",
                                            )?;
                                            let medication_fields = slots(
                                                medications,
                                                &["name", "outcome", "note"],
                                                MEDICATION_SLOTS,
                                                "a medication needs a name, an outcome and a note",
                                            )?;
                                            let mark_fields = slots(
                                                marks,
                                                &["where", "what", "reported_to"],
                                                MARK_SLOTS,
                                                "a mark needs where, what and reported_to",
                                            )?;
                                            let fields: Vec<String> = departure
                                                .iter()
                                                .map(|field| field.to_string())
                                                .chain(
                                                    [
                                                        food_and_drink,
                                                        client_notes,
                                                        incidents,
                                                        incidents_reported_to,
                                                        home_left_safe,
                                                        clock_out_reason,
                                                        marks_noticed,
                                                    ]
                                                        .into_iter()
                                                        .map(str::to_string),
                                                )
                                                .chain(task_fields)
                                                .chain(medication_fields)
                                                .chain(mark_fields)
                                                .chain([
                                                    minutes_from_end.to_string(),
                                                    early_late_reason.to_string(),
                                                ])
                                                .collect();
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
                                                            "the clock-out file could not be opened"
                                                        })?;
                                                    tokio::io::AsyncWriteExt::write_all(
                                                            &mut handle,
                                                            line.as_bytes(),
                                                        )
                                                        .await
                                                        .map_err(|error| {
                                                            tracing::Span::current()
                                                                .record("message", tracing::field::display(&error));
                                                            "the clock-out file could not be written"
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
                                                    link.link_type = GraphListLink::LINK_TYPE_ASSET_TYPE_TEXT_CLOCK_OUT;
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
                                            clocked.clock_out = now.timestamp().rem_euclid(86_400)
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
                                            "clock_out takes tasks, medications, marks_noticed, marks, food_and_drink, client_notes, incidents, incidents_reported_to, home_left_safe, clock_out_reason and early_late_reason",
                                        )
                                    }
                                }
                            }
                            _ => Err("no such tool"),
                        };
                        match called {
                            Ok(line) => (line, Ok(String::from("clocked out"))),
                            Err(error) => (entry, Err(error)),
                        }
                    },
                )
                .await?;
            answer
        }
    };
    if answer.contains(FIELD) || answer.contains(ENTRY) || answer.contains('\0') {
        return Err("the answer holds a delimiter of the chat or a zero byte");
    }
    let comment = [
        chrono::Utc::now().timestamp_millis().to_string().as_str(),
        FIELD,
        answer.as_str(),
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
