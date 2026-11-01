use super::*;
pub async fn command(
    db_service: &(impl DbService + IdService),
    media_dir: &str,
    anthropic_url: &str,
    anthropic_api_key: &str,
    anthropic_model: &str,
    rota_model: &str,
    rota_edit_chars: usize,
    user_id: u64,
    user_type: u8,
    post_id: u64,
) -> Result<(), &'static str> {
    if anthropic_api_key.is_empty() {
        return Err("ANTHROPIC_API_KEY is not set");
    }
    let post = match db_service.id::<ChatListPost>(post_id).await? {
        Some(post) if post.kind == u16::from(KIND_CHAT_LIST_POST) && post.user_id == user_id => {
            post
        }
        _ => return Err("no chat of this user"),
    };
    if post.post_type != ChatListPost::POST_TYPE_ROTA {
        return Err("the chat is not a rota chat");
    }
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
    let bot = match db_service.id::<UserListId>(bot_link.a_id).await? {
        Some(bot)
            if bot.kind == u16::from(KIND_USER_LIST_ID)
                && bot.user_type == UserListId::USER_TYPE_BOT =>
        {
            bot
        }
        _ => return Err("the rota link points at no bot user"),
    };
    let post_link_count = db_service
        .filter1000(
            KIND_GRAPH_LIST_LINK,
            |link: &GraphListLink| link.a_id == post.id,
            &mut found_links,
        )
        .await?;
    if post_link_count == 1000 {
        return Err("a read of 1,000 links is cut short");
    }
    if !found_links[..post_link_count].iter().any(|link| {
        unsafe { link.assume_init_ref() }.link_type
            == GraphListLink::LINK_TYPE_CHAT_LIST_POST_RECIPIENT
            && unsafe { link.assume_init_ref() }.b_id == bot.id
    }) {
        return Err("the chat is not a rota chat with the rota bot");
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
    if reply_count == 1000 {
        return Err("a read of 1,000 replies is cut short");
    }
    let mut bot_file = None;
    let mut manager_said = "".to_string();
    let mut bot_said = "".to_string();
    for reply in found_replies[..reply_count]
        .iter()
        .map(|reply| unsafe { reply.assume_init_ref() })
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
        let mut path_bytes = [0u8; 1024];
        let mut path = Written {
            bytes: &mut path_bytes,
            len: 0,
        };
        write!(path, "{}/{}", media_dir, file_name).map_err(|_| OVERFLOW)?;
        let said = tokio::fs::read_to_string(path.text())
            .await
            .map_err(|error| {
                tracing::Span::current().record("message", tracing::field::display(&error));
                "failed to read a reply of the chat"
            })?;
        if said.len() > MAX_TEXT_BYTES {
            return Err("a reply of the chat is longer than 65,536 bytes");
        }
        match reply.user_id == bot.id {
            true => {
                bot_said = said;
                bot_file = Some(file);
            }
            false => manager_said = said,
        }
    }
    let mut comments = [(0i64, 0u8, 0usize, 0usize); MAX_COMMENTS];
    let mut comment_count = 0usize;
    for (speaker, said) in [(0u8, manager_said.as_str()), (1u8, bot_said.as_str())] {
        if !said.is_empty() && !said.ends_with(ENTRY) {
            return Err("a reply of the chat does not end with U+001E");
        }
        let mut at = 0usize;
        for comment in said.split(ENTRY) {
            let start = at;
            at += comment.len() + ENTRY.len();
            if comment.is_empty() {
                continue;
            }
            if comment.split(FIELD).count() != 14 {
                return Err("a comment of the chat is not 14 fields");
            }
            let time = comment
                .split(FIELD)
                .next()
                .ok_or("a comment of the chat has no time")?
                .parse::<i64>()
                .map_err(|_| "a comment's time in the chat is not a number")?;
            if comment_count == MAX_COMMENTS {
                return Err("the chat holds more than 2,048 comments");
            }
            comments[comment_count] = (time, speaker, start, start + comment.len());
            comment_count += 1;
        }
    }
    comments[..comment_count].sort_unstable_by_key(|comment| (comment.0, comment.1, comment.2));
    let mut edit_room = false;
    for comment in bot_said.split(ENTRY) {
        let mut fields = comment.split(FIELD);
        fields.next();
        match fields.next() {
            Some(text) => match text.lines().next() {
                Some(first) if first.contains(": cost ") => edit_room = true,
                _ => {}
            },
            None => {}
        }
    }
    let mut manager_chars = 0usize;
    for &(_, speaker, start, end) in &comments[..comment_count] {
        if speaker == 0 {
            let mut fields = manager_said[start..end].split(FIELD);
            fields.next();
            manager_chars = fields
                .next()
                .ok_or("a comment of the chat has no text")?
                .chars()
                .count();
        }
    }
    let mut capped_bytes = [0u8; 512];
    let mut capped = Written {
        bytes: &mut capped_bytes,
        len: 0,
    };
    if cap(edit_room, manager_chars, rota_edit_chars, &mut capped)? {
        return append_capped(media_dir, bot_file, capped.text());
    }
    let mut conversation_bytes = [0u8; 2 * MAX_TEXT_BYTES];
    let mut conversation = Written {
        bytes: &mut conversation_bytes,
        len: 0,
    };
    for &(_, speaker, start, end) in &comments[..comment_count] {
        let comment = match speaker {
            0 => &manager_said[start..end],
            _ => &bot_said[start..end],
        };
        let mut fields = comment.split(FIELD);
        fields.next();
        let text = fields.next().ok_or("a comment of the chat has no text")?;
        write!(
            conversation,
            "{}: {}",
            match speaker {
                0 => "Manager",
                _ => "Assistant",
            },
            text
        )
        .map_err(|_| "the chat's conversation is longer than 131,072 bytes")?;
        for slot in fields.by_ref().take(10) {
            let asset_id = slot
                .parse::<u64>()
                .map_err(|_| "a comment's attachment in the chat is not a number")?;
            if asset_id == 0 || speaker != 0 {
                continue;
            }
            match db_service.id::<AssetListFile>(asset_id).await? {
                Some(attached)
                    if attached.kind == u16::from(KIND_ASSET_LIST_FILE)
                        && attached.user_id == user_id
                        && attached.asset_type == AssetListFile::ASSET_TYPE_TEXT =>
                {
                    let mut attached_name_bytes = [0u8; 24];
                    let attached_name = attached.file_name(&mut attached_name_bytes)?;
                    if edit_room {
                        write!(
                            conversation,
                            "\n[file {} attached; the server holds it]",
                            attached_name
                        )
                        .map_err(|_| "the chat's conversation is longer than 131,072 bytes")?;
                        continue;
                    }
                    let mut path_bytes = [0u8; 1024];
                    let mut path = Written {
                        bytes: &mut path_bytes,
                        len: 0,
                    };
                    write!(path, "{}/{}", media_dir, attached_name).map_err(|_| OVERFLOW)?;
                    let content =
                        tokio::fs::read_to_string(path.text())
                            .await
                            .map_err(|error| {
                                tracing::Span::current()
                                    .record("message", tracing::field::display(&error));
                                "failed to read an attached file"
                            })?;
                    if content.len() > MAX_TEXT_BYTES {
                        return Err("an attached file is longer than 65,536 bytes");
                    }
                    write!(
                        conversation,
                        "\n[file {}]\n{}\n[end of file]",
                        attached_name, content
                    )
                    .map_err(|_| "the chat's conversation is longer than 131,072 bytes")?;
                }
                Some(attached)
                    if attached.kind == u16::from(KIND_ASSET_LIST_FILE)
                        && attached.user_id == user_id
                        && attached.asset_type == AssetListFile::ASSET_TYPE_IMAGE =>
                {
                    conversation
                        .write_str("\n[a photo was attached; the assistant reads text files only]")
                        .map_err(|_| "the chat's conversation is longer than 131,072 bytes")?;
                }
                Some(attached)
                    if attached.kind == u16::from(KIND_ASSET_LIST_FILE)
                        && attached.user_id == user_id =>
                {
                    conversation
                        .write_str(
                            "\n[a file of a kind the assistant cannot read was attached; it needs the content as text, .txt or .csv]",
                        )
                        .map_err(|_| {
                            "the chat's conversation is longer than 131,072 bytes"
                        })?;
                }
                _ => return Err("a comment's attachment is not a file of this user"),
            }
        }
        conversation
            .write_str("\n")
            .map_err(|_| "the chat's conversation is longer than 131,072 bytes")?;
    }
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
    let mut travel_file = None;
    if let Some(rules) = rules_file {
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
    }
    let rules_now = match rules_file {
        Some(file) => {
            let mut name_bytes = [0u8; 24];
            let name = file.file_name(&mut name_bytes)?;
            let mut path_bytes = [0u8; 1024];
            let mut path = Written {
                bytes: &mut path_bytes,
                len: 0,
            };
            write!(path, "{}/{}", media_dir, name).map_err(|_| OVERFLOW)?;
            Some(
                tokio::fs::read_to_string(path.text())
                    .await
                    .map_err(|error| {
                        tracing::Span::current().record("message", tracing::field::display(&error));
                        "the rules file could not be read"
                    })?,
            )
        }
        None => None,
    };
    let travel_now = match travel_file {
        Some(file) => {
            let mut name_bytes = [0u8; 24];
            let name = file.file_name(&mut name_bytes)?;
            let mut path_bytes = [0u8; 1024];
            let mut path = Written {
                bytes: &mut path_bytes,
                len: 0,
            };
            write!(path, "{}/{}", media_dir, name).map_err(|_| OVERFLOW)?;
            Some(
                tokio::fs::read_to_string(path.text())
                    .await
                    .map_err(|error| {
                        tracing::Span::current().record("message", tracing::field::display(&error));
                        "the travel file could not be read"
                    })?,
            )
        }
        None => None,
    };
    let tools = serde_json::json!(
        [{ "name" : "write_rules", "description" :
        "Write the complete rules file in the language. Refused with the line and column when it does not parse; then the file is unchanged.",
        "input_schema" : { "type" : "object", "properties" : { "text" : { "type" :
        "string", "description" : "The whole rules file." } }, "required" : ["text"] },
        }, { "name" : "write_travel", "description" :
        "Write the complete travel file: one line per direction, 'A to B: car N minutes, bike N minutes, walk N minutes, public transport N minutes', only the ways the provider gave. Names must be people of the rules file. The answer lists the journeys a rota would still need.",
        "input_schema" : { "type" : "object", "properties" : { "text" : { "type" :
        "string", "description" : "The whole travel file." } }, "required" : ["text"] },
        }, { "name" : "collate_history", "description" :
        "Collate clock records into facts per care worker: one record per line, 'DAY WORKER at SERVICE USER PART: arrived HH:MM' or 'DAY WORKER at SERVICE USER PART: missed', DAY mon..sun, the people named as in the rules file. Needs the rules file. Answers each carer's calls, completed and on time; refused with the wrong lines when a line is not a record.",
        "input_schema" : { "type" : "object", "properties" : { "text" : { "type" :
        "string", "description" : "The clock records, one per line." } }, "required" :
        ["text"] }, }, { "name" : "make_rota", "description" :
        "Build the rota of one day from the rules file and the travel file. Needs the rules and every journey of the day.",
        "input_schema" : { "type" : "object", "properties" : { "day" : { "type" :
        "string", "description" :
        "monday, tuesday, wednesday, thursday, friday, saturday or sunday" } },
        "required" : ["day"] }, }, { "name" : "edit_rota", "description" :
        "Change the latest rota of this chat by hand, without the solver: one line per change, '<service user> <part>: <carer>, <carer>', with 'starts hh:mm' as a field to move the call and 'nobody' to leave it uncovered. Checks the change against the rules first. When it crosses none, the rota is changed in place and the answer says so. When it crosses some, the answer names them in plain words and nothing is changed until the manager confirms: then call again with confirmed true and the rota is changed in place. The rota's cost is not recomputed.",
        "input_schema" : { "type" : "object", "properties" : { "changes" : { "type" :
        "string", "description" : "The changes, one per line." }, "confirmed" : { "type"
        : "boolean", "description" :
        "true only after the manager, told what the change crosses, said to go ahead" }
        }, "required" : ["changes"] }, },]
    );
    let bot_text = bot_said.as_str();
    let messages = match message(
        edit_room,
        rules_now.as_deref(),
        travel_now.as_deref(),
        conversation.text(),
    )? {
        serde_json::Value::Array(messages) => messages,
        _ => return Err("the message could not be built"),
    };
    let (_, answer) = crate::commands::ai_loop::command(
            anthropic_url,
            anthropic_api_key,
            anthropic_model,
            SYSTEM,
            &tools,
            messages,
            (rules_file, travel_file),
            |
                files: (Option<AssetListFile>, Option<AssetListFile>),
                name,
                input: serde_json::Value|
            async move {
                let (rules_file, travel_file) = files;
                let mut said_bytes = [0u8; 32768];
                let mut said = Written {
                    bytes: &mut said_bytes,
                    len: 0,
                };
                let called: Result<
                    (Option<AssetListFile>, Option<AssetListFile>),
                    &'static str,
                > = match name.as_str() {
                    "write_rules" => {
                        match input["text"].as_str() {
                            None => Err("write_rules takes text"),
                            Some(text) => {
                                async {
                                    let bytes = text.as_bytes();
                                    if bytes.len() > MAX_TEXT_BYTES {
                                        return Err("the rules file is longer than 65,536 bytes");
                                    }
                                    if !check_rules(bytes, &mut said)? {
                                        return Ok((rules_file, travel_file));
                                    }
                                    let written = match rules_file {
                                        Some(file) => {
                                            let mut name_bytes = [0u8; 24];
                                            let file_name = file.file_name(&mut name_bytes)?;
                                            let mut path_bytes = [0u8; 1024];
                                            let mut path = Written {
                                                bytes: &mut path_bytes,
                                                len: 0,
                                            };
                                            write!(path, "{}/{}", media_dir, file_name)
                                                .map_err(|_| OVERFLOW)?;
                                            tokio::fs::write(path.text(), bytes)
                                                .await
                                                .map_err(|error| {
                                                    tracing::Span::current()
                                                        .record("message", tracing::field::display(&error));
                                                    "the rules file could not be written"
                                                })?;
                                            file
                                        }
                                        None => {
                                            let file = crate::asset::list_file::handle::post_list_file(
                                                    db_service,
                                                    media_dir,
                                                    user_id,
                                                    AssetListFile::ASSET_TYPE_TEXT,
                                                    AssetListFile::MIME_TEXT_PLAIN,
                                                    bytes,
                                                )
                                                .await?;
                                            let mut link: GraphListLink = unsafe { std::mem::zeroed() };
                                            link.a_id = file.id;
                                            link.b_id = 0;
                                            link.link_type = GraphListLink::LINK_TYPE_ASSET_TYPE_TEXT_ROTA_RULES;
                                            crate::graph::list_link::handle::post_list_link(
                                                    db_service,
                                                    user_id,
                                                    user_type,
                                                    link,
                                                )
                                                .await?;
                                            file
                                        }
                                    };
                                    let travel_text = match travel_file {
                                        Some(travel) => {
                                            let mut name_bytes = [0u8; 24];
                                            let travel_name = travel.file_name(&mut name_bytes)?;
                                            let mut path_bytes = [0u8; 1024];
                                            let mut path = Written {
                                                bytes: &mut path_bytes,
                                                len: 0,
                                            };
                                            write!(path, "{}/{}", media_dir, travel_name)
                                                .map_err(|_| OVERFLOW)?;
                                            Some(
                                                tokio::fs::read_to_string(path.text())
                                                    .await
                                                    .map_err(|error| {
                                                        tracing::Span::current()
                                                            .record("message", tracing::field::display(&error));
                                                        "the travel file could not be read"
                                                    })?,
                                            )
                                        }
                                        None => None,
                                    };
                                    rules_summary(bytes, travel_text.as_deref(), &mut said)?;
                                    Ok((Some(written), travel_file))
                                }
                                    .await
                            }
                        }
                    }
                    "write_travel" => {
                        match (input["text"].as_str(), rules_file) {
                            (None, _) => Err("write_travel takes text"),
                            (_, None) => {
                                Err(
                                    "no rules file yet: write the rules first, so the people are known",
                                )
                            }
                            (Some(text), Some(rules)) => {
                                async {
                                    if text.len() > MAX_TEXT_BYTES {
                                        return Err("the travel file is longer than 65,536 bytes");
                                    }
                                    let mut name_bytes = [0u8; 24];
                                    let rules_name = rules.file_name(&mut name_bytes)?;
                                    let mut path_bytes = [0u8; 1024];
                                    let mut path = Written {
                                        bytes: &mut path_bytes,
                                        len: 0,
                                    };
                                    write!(path, "{}/{}", media_dir, rules_name)
                                        .map_err(|_| OVERFLOW)?;
                                    let rules_text = tokio::fs::read_to_string(path.text())
                                        .await
                                        .map_err(|error| {
                                            tracing::Span::current()
                                                .record("message", tracing::field::display(&error));
                                            "the rules file could not be read"
                                        })?;
                                    let mut canonical_bytes = [0u8; MAX_TEXT_BYTES];
                                    let mut canonical = Written {
                                        bytes: &mut canonical_bytes,
                                        len: 0,
                                    };
                                    if !travel_report(
                                        rules_text.as_bytes(),
                                        text.as_bytes(),
                                        &mut canonical,
                                        &mut said,
                                    )? {
                                        return Ok((rules_file, travel_file));
                                    }
                                    let written = match travel_file {
                                        Some(file) => {
                                            let mut travel_name_bytes = [0u8; 24];
                                            let travel_name = file.file_name(&mut travel_name_bytes)?;
                                            let mut travel_path_bytes = [0u8; 1024];
                                            let mut travel_path = Written {
                                                bytes: &mut travel_path_bytes,
                                                len: 0,
                                            };
                                            write!(travel_path, "{}/{}", media_dir, travel_name)
                                                .map_err(|_| OVERFLOW)?;
                                            tokio::fs::write(
                                                    travel_path.text(),
                                                    &canonical.bytes[..canonical.len],
                                                )
                                                .await
                                                .map_err(|error| {
                                                    tracing::Span::current()
                                                        .record("message", tracing::field::display(&error));
                                                    "the travel file could not be written"
                                                })?;
                                            file
                                        }
                                        None => {
                                            let file = crate::asset::list_file::handle::post_list_file(
                                                    db_service,
                                                    media_dir,
                                                    user_id,
                                                    AssetListFile::ASSET_TYPE_TEXT,
                                                    AssetListFile::MIME_TEXT_PLAIN,
                                                    &canonical.bytes[..canonical.len],
                                                )
                                                .await?;
                                            let mut link: GraphListLink = unsafe { std::mem::zeroed() };
                                            link.a_id = file.id;
                                            link.b_id = rules.id;
                                            link.link_type = GraphListLink::LINK_TYPE_ASSET_TYPE_TEXT_ROTA_TRAVEL;
                                            crate::graph::list_link::handle::post_list_link(
                                                    db_service,
                                                    user_id,
                                                    user_type,
                                                    link,
                                                )
                                                .await?;
                                            file
                                        }
                                    };
                                    Ok((rules_file, Some(written)))
                                }
                                    .await
                            }
                        }
                    }
                    "collate_history" => {
                        match (input["text"].as_str(), rules_file) {
                            (None, _) => Err("collate_history takes text"),
                            (_, None) => {
                                Err(
                                    "no rules file yet: write the rules first, so the people and their calls are known",
                                )
                            }
                            (Some(text), Some(rules)) => {
                                async {
                                    if text.len() > MAX_TEXT_BYTES {
                                        return Err(
                                            "the clock records are longer than 65,536 bytes",
                                        );
                                    }
                                    let mut name_bytes = [0u8; 24];
                                    let rules_name = rules.file_name(&mut name_bytes)?;
                                    let mut path_bytes = [0u8; 1024];
                                    let mut path = Written {
                                        bytes: &mut path_bytes,
                                        len: 0,
                                    };
                                    write!(path, "{}/{}", media_dir, rules_name)
                                        .map_err(|_| OVERFLOW)?;
                                    let rules_text = tokio::fs::read_to_string(path.text())
                                        .await
                                        .map_err(|error| {
                                            tracing::Span::current()
                                                .record("message", tracing::field::display(&error));
                                            "the rules file could not be read"
                                        })?;
                                    history_report(
                                        rules_text.as_bytes(),
                                        text.as_bytes(),
                                        &mut said,
                                    )?;
                                    Ok((rules_file, travel_file))
                                }
                                    .await
                            }
                        }
                    }
                    "make_rota" => {
                        match (
                            input["day"]
                                .as_str()
                                .and_then(|word| {
                                    DAYS.iter().position(|day| day.eq_ignore_ascii_case(word))
                                }),
                            rules_file,
                        ) {
                            (None, _) => {
                                Err(
                                    "make_rota takes day: monday, tuesday, wednesday, thursday, friday, saturday or sunday",
                                )
                            }
                            (_, None) => {
                                Err("no rules file yet: nothing to build a rota from")
                            }
                            (Some(day), Some(rules)) => {
                                async {
                                    let travel = match travel_file {
                                        Some(travel) => travel,
                                        None => {
                                            said.write_str(
                                                    "no travel file yet: a rota needs the travel times between every two addresses of the day; ask the manager for them",
                                                )
                                                .map_err(|_| OVERFLOW)?;
                                            return Ok((rules_file, travel_file));
                                        }
                                    };
                                    let mut rules_name_bytes = [0u8; 24];
                                    let rules_name = rules.file_name(&mut rules_name_bytes)?;
                                    let mut rules_path_bytes = [0u8; 1024];
                                    let mut rules_path = Written {
                                        bytes: &mut rules_path_bytes,
                                        len: 0,
                                    };
                                    write!(rules_path, "{}/{}", media_dir, rules_name)
                                        .map_err(|_| OVERFLOW)?;
                                    let rules_text = tokio::fs::read_to_string(
                                            rules_path.text(),
                                        )
                                        .await
                                        .map_err(|error| {
                                            tracing::Span::current()
                                                .record("message", tracing::field::display(&error));
                                            "the rules file could not be read"
                                        })?;
                                    let mut travel_name_bytes = [0u8; 24];
                                    let travel_name = travel.file_name(&mut travel_name_bytes)?;
                                    let mut travel_path_bytes = [0u8; 1024];
                                    let mut travel_path = Written {
                                        bytes: &mut travel_path_bytes,
                                        len: 0,
                                    };
                                    write!(travel_path, "{}/{}", media_dir, travel_name)
                                        .map_err(|_| OVERFLOW)?;
                                    let travel_text = tokio::fs::read_to_string(
                                            travel_path.text(),
                                        )
                                        .await
                                        .map_err(|error| {
                                            tracing::Span::current()
                                                .record("message", tracing::field::display(&error));
                                            "the travel file could not be read"
                                        })?;
                                    let mut data_bytes = [0u8; MAX_TEXT_BYTES];
                                    let mut data = Written {
                                        bytes: &mut data_bytes,
                                        len: 0,
                                    };
                                    if !rota_data(
                                        rules_text.as_bytes(),
                                        travel_text.as_bytes(),
                                        day,
                                        &mut data,
                                        &mut said,
                                    )? {
                                        return Ok((rules_file, travel_file));
                                    }
                                    let mut data_path_bytes = [0u8; 1024];
                                    let mut data_path = Written {
                                        bytes: &mut data_path_bytes,
                                        len: 0,
                                    };
                                    write!(
                                        data_path, "{}/rota-{}-{}.dzn", std::env::temp_dir()
                                        .display(), rules.id, day
                                    )
                                        .map_err(|_| OVERFLOW)?;
                                    tokio::fs::write(data_path.text(), &data.bytes[..data.len])
                                        .await
                                        .map_err(|error| {
                                            tracing::Span::current()
                                                .record("message", tracing::field::display(&error));
                                            "the solver input could not be written"
                                        })?;
                                    let output = tokio::process::Command::new("minizinc")
                                        .args([
                                            "--solver",
                                            "cp-sat",
                                            "--output-mode",
                                            "json",
                                            "--intermediate-solutions",
                                            "--time-limit",
                                        ])
                                        .arg((SOLVE_SECONDS * 1000).to_string())
                                        .arg("-p")
                                        .arg(
                                            std::thread::available_parallelism()
                                                .map_err(|_| "the machine's core count could not be read")?
                                                .to_string(),
                                        )
                                        .arg(rota_model)
                                        .arg(data_path.text())
                                        .output()
                                        .await
                                        .map_err(|error| {
                                            tracing::Span::current()
                                                .record("message", tracing::field::display(&error));
                                            "minizinc could not be run"
                                        })?;
                                    rota_report(
                                        rules_text.as_bytes(),
                                        day,
                                        &output.stdout,
                                        &output.stderr,
                                        SOLVE_SECONDS,
                                        &mut said,
                                    )?;
                                    Ok((rules_file, travel_file))
                                }
                                    .await
                            }
                        }
                    }
                    "edit_rota" => {
                        match (
                            input["changes"].as_str(),
                            rules_file,
                            travel_file,
                            bot_file,
                        ) {
                            (None, _, _, _) => {
                                Err("edit_rota takes changes, one per line")
                            }
                            (_, None, _, _) => {
                                Err("no rules file yet: nothing to check a change against")
                            }
                            (_, _, None, _) => {
                                Err("no travel file yet: nothing to check a change against")
                            }
                            (_, _, _, None) => Err("no rota in this chat to change yet"),
                            (
                                Some(changes),
                                Some(rules),
                                Some(travel),
                                Some(bot_file),
                            ) => {
                                async {
                                    let mut rules_name_bytes = [0u8; 24];
                                    let rules_name = rules.file_name(&mut rules_name_bytes)?;
                                    let mut rules_path_bytes = [0u8; 1024];
                                    let mut rules_path = Written {
                                        bytes: &mut rules_path_bytes,
                                        len: 0,
                                    };
                                    write!(rules_path, "{}/{}", media_dir, rules_name)
                                        .map_err(|_| OVERFLOW)?;
                                    let rules_text = tokio::fs::read_to_string(
                                            rules_path.text(),
                                        )
                                        .await
                                        .map_err(|error| {
                                            tracing::Span::current()
                                                .record("message", tracing::field::display(&error));
                                            "the rules file could not be read"
                                        })?;
                                    let mut travel_name_bytes = [0u8; 24];
                                    let travel_name = travel.file_name(&mut travel_name_bytes)?;
                                    let mut travel_path_bytes = [0u8; 1024];
                                    let mut travel_path = Written {
                                        bytes: &mut travel_path_bytes,
                                        len: 0,
                                    };
                                    write!(travel_path, "{}/{}", media_dir, travel_name)
                                        .map_err(|_| OVERFLOW)?;
                                    let travel_text = tokio::fs::read_to_string(
                                            travel_path.text(),
                                        )
                                        .await
                                        .map_err(|error| {
                                            tracing::Span::current()
                                                .record("message", tracing::field::display(&error));
                                            "the travel file could not be read"
                                        })?;
                                    let mut latest = "";
                                    let mut latest_start = 0usize;
                                    let mut at = 0usize;
                                    for comment in bot_text.split(ENTRY) {
                                        let start = at;
                                        at += comment.len() + ENTRY.len();
                                        let mut fields = comment.split(FIELD);
                                        let time_len = match fields.next() {
                                            Some(time) => time.len(),
                                            None => continue,
                                        };
                                        match fields.next() {
                                            Some(text) => {
                                                match text.lines().next() {
                                                    Some(first) if first.contains(": cost ") => {
                                                        latest = text;
                                                        latest_start = start + time_len + FIELD.len();
                                                    }
                                                    _ => {}
                                                }
                                            }
                                            None => {}
                                        }
                                    }
                                    if latest.is_empty() {
                                        said.write_str(
                                                "no rota in this chat to change yet: generate one first",
                                            )
                                            .map_err(|_| OVERFLOW)?;
                                        return Ok((rules_file, travel_file));
                                    }
                                    let confirmed = match input["confirmed"].as_bool() {
                                        Some(confirmed) => confirmed,
                                        None => false,
                                    };
                                    let mut rota_bytes = [0u8; 32768];
                                    let mut rota = Written {
                                        bytes: &mut rota_bytes,
                                        len: 0,
                                    };
                                    if !edit_rota(
                                        rules_text.as_bytes(),
                                        travel_text.as_bytes(),
                                        latest,
                                        changes,
                                        confirmed,
                                        &mut rota,
                                        &mut said,
                                    )? {
                                        return Ok((rules_file, travel_file));
                                    }
                                    let mut file_name_bytes = [0u8; 24];
                                    let file_name = bot_file.file_name(&mut file_name_bytes)?;
                                    let mut path_bytes = [0u8; 1024];
                                    let mut path = Written {
                                        bytes: &mut path_bytes,
                                        len: 0,
                                    };
                                    write!(path, "{}/{}", media_dir, file_name)
                                        .map_err(|_| OVERFLOW)?;
                                    let mut handle = tokio::fs::OpenOptions::new()
                                        .write(true)
                                        .truncate(true)
                                        .open(path.text())
                                        .await
                                        .map_err(|error| {
                                            tracing::Span::current()
                                                .record("message", tracing::field::display(&error));
                                            "the bot's reply file could not be opened"
                                        })?;
                                    for piece in [
                                        bot_text[..latest_start].as_bytes(),
                                        &rota.bytes[..rota.len],
                                        bot_text[latest_start + latest.len()..].as_bytes(),
                                    ] {
                                        tokio::io::AsyncWriteExt::write_all(&mut handle, piece)
                                            .await
                                            .map_err(|error| {
                                                tracing::Span::current()
                                                    .record("message", tracing::field::display(&error));
                                                "the bot's reply file could not be written"
                                            })?;
                                    }
                                    Ok((rules_file, travel_file))
                                }
                                    .await
                            }
                        }
                    }
                    _ => Err("no such tool"),
                };
                match called {
                    Ok((rules_file, travel_file)) => {
                        ((rules_file, travel_file), Ok(said.text().to_string()))
                    }
                    Err(error) => ((rules_file, travel_file), Err(error)),
                }
            },
        )
        .await?;
    append_answer(db_service, media_dir, &bot, &post, bot_file, &answer).await
}
